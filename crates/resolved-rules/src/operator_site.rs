//! Shared lowering and evidence requests for written primitive operators.
use ra_ap_syntax::{
    AstNode, SyntaxNode, TextRange,
    ast::{self, BinaryOp, CmpOp, Expr, LogicOp, Ordering},
};
use whippy_candidate::Candidate;
use whippy_evidence::{Ask, Facts};
use whippy_levels::Lint;

use crate::operator_value::strip;
use crate::{
    absurd_extreme_comparisons, implicit_saturating_add, implicit_saturating_sub,
    impossible_comparisons, panicking_overflow_checks, redundant_comparisons,
};

pub enum Site {
    Arithmetic(crate::arithmetic_identity::Arithmetic),
    Extreme(absurd_extreme_comparisons::Comparison),
    Overflow(panicking_overflow_checks::Comparison),
    Ordered(crate::ordered_comparisons::Conjunction),
    SaturatingAdd(implicit_saturating_add::Increment),
    SaturatingSub(implicit_saturating_sub::Subtraction),
}

impl Site {
    pub fn lower(
        node: &SyntaxNode,
        questions: &mut Vec<Self>,
        current_const_msrv: impl FnOnce() -> bool,
    ) {
        if ast::BinExpr::can_cast(node.kind())
            && let Some(bin) = ast::BinExpr::cast(node.clone())
            && let Some(op) = bin.op_kind()
            && let Some(lhs) = bin.lhs().and_then(strip)
            && let Some(rhs) = bin.rhs().and_then(strip)
        {
            let range = location(node);
            match op {
                BinaryOp::ArithOp(op) => questions.extend(
                    crate::arithmetic_identity::Arithmetic::lower(&bin, &lhs, &rhs, op, range)
                        .map(Self::Arithmetic),
                ),
                BinaryOp::CmpOp(CmpOp::Ord { ordering, strict }) => {
                    let (less, greater) = if ordering == Ordering::Less {
                        (&lhs, &rhs)
                    } else {
                        (&rhs, &lhs)
                    };
                    questions.extend(
                        absurd_extreme_comparisons::Comparison::lower(less, greater, strict, range)
                            .map(Self::Extreme),
                    );
                    if strict {
                        questions.extend(
                            panicking_overflow_checks::Comparison::lower(less, greater, range)
                                .map(Self::Overflow),
                        );
                    }
                },
                BinaryOp::LogicOp(LogicOp::And) => questions.extend(
                    crate::ordered_comparisons::Conjunction::lower(lhs, rhs, range)
                        .map(Self::Ordered),
                ),
                BinaryOp::LogicOp(LogicOp::Or)
                | BinaryOp::CmpOp(CmpOp::Eq { .. })
                | BinaryOp::Assignment { .. } => {},
            }
        } else if let Some(branch) = ast::IfExpr::cast(node.clone()) {
            questions.extend(
                implicit_saturating_add::Increment::lower(&branch).map(Self::SaturatingAdd),
            );
            if !crate::saturating_guard::in_constant_context(node) || current_const_msrv() {
                questions.extend(
                    implicit_saturating_sub::Subtraction::lower(&branch).map(Self::SaturatingSub),
                );
            }
        }
    }

    fn range(&self) -> TextRange {
        match self {
            Self::Arithmetic(site) => site.range,
            Self::Extreme(site) => site.range,
            Self::Overflow(site) => site.range,
            Self::Ordered(site) => site.range,
            Self::SaturatingAdd(site) => site.range,
            Self::SaturatingSub(site) => site.range,
        }
    }

    pub fn asks(&self, enabled: impl Fn(TextRange, &'static Lint<'static>) -> bool) -> Vec<Ask> {
        let enabled = |lint| enabled(self.range(), lint);
        match self {
            Self::Arithmetic(site) => site.asks(enabled),
            Self::Extreme(site) if enabled(&absurd_extreme_comparisons::LINT) => site.asks(),
            Self::Overflow(site) if enabled(&panicking_overflow_checks::LINT) => site.asks(),
            Self::Ordered(site)
                if enabled(&redundant_comparisons::LINT)
                    || enabled(&impossible_comparisons::LINT) =>
            {
                site.asks()
            },
            Self::SaturatingAdd(site) if enabled(&implicit_saturating_add::LINT) => site.asks(),
            Self::SaturatingSub(site) if enabled(&implicit_saturating_sub::LINT) => site.asks(),
            Self::Extreme(_)
            | Self::Overflow(_)
            | Self::Ordered(_)
            | Self::SaturatingAdd(_)
            | Self::SaturatingSub(_) => Vec::new(),
        }
    }

    #[must_use]
    pub fn check(&self, facts: &Facts) -> std::vec::IntoIter<Candidate> {
        let mut findings = Vec::new();
        match self {
            Self::Arithmetic(site) => site.check(facts, &mut findings),
            Self::Extreme(site) => findings.extend(site.check(facts)),
            Self::Overflow(site) => findings.extend(site.check(facts)),
            Self::Ordered(site) => {
                if let Some(proof) = site.prove(facts) {
                    findings.extend(
                        redundant_comparisons::check(proof)
                            .or_else(|| impossible_comparisons::check(proof)),
                    );
                }
            },
            Self::SaturatingAdd(site) => findings.extend(site.check(facts)),
            Self::SaturatingSub(site) => findings.extend(site.check(facts)),
        }
        findings.into_iter()
    }
}

pub(crate) fn location(node: &SyntaxNode) -> TextRange {
    node.ancestors()
        .skip(1)
        .take_while(|parent| ast::ParenExpr::can_cast(parent.kind()))
        .last()
        .map_or_else(
            || crate::code_range(node),
            |outer| crate::code_range(&outer),
        )
}

pub(crate) fn reverse(op: CmpOp) -> CmpOp {
    match op {
        CmpOp::Eq { .. } => op,
        CmpOp::Ord { ordering, strict } => CmpOp::Ord {
            ordering: match ordering {
                Ordering::Less => Ordering::Greater,
                Ordering::Greater => Ordering::Less,
            },
            strict,
        },
    }
}

/// Match a single named place without dereferencing, indexing or calling.
pub(crate) fn same_place(left: &Expr, right: &Expr) -> bool {
    let (Expr::PathExpr(left), Expr::PathExpr(right)) = (left, right) else {
        return false;
    };
    let local = |path: &ast::PathExpr| {
        let path = path.path()?;
        if path.qualifier().is_some() {
            return None;
        }
        path.segment()?.name_ref()
    };
    local(left)
        .zip(local(right))
        .is_some_and(|(left, right)| left.text() == right.text())
}
