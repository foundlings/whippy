//! Shared lowering and evidence requests for written primitive operators.
use ra_ap_syntax::{
    AstNode, SyntaxNode, TextRange,
    ast::{self, ArithOp, BinaryOp, CmpOp, Expr, HasAttrs, LogicOp, Ordering},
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
    ManualRangeContains(crate::manual_range_contains::Site),
    MinMax(crate::min_max::Site),
    ManualIsMultipleOf(crate::manual_is_multiple_of::Site),
    ManualRemEuclid(crate::manual_rem_euclid::Site),
    ManualDivCeil(crate::manual_div_ceil::Site),
    ManualSaturatingArithmetic(crate::manual_saturating_arithmetic::Site),
    ManualAbsDiff(crate::manual_abs_diff::Site),
    InvertedSaturatingSub(crate::inverted_saturating_sub::Site),
    ManualClamp(crate::manual_clamp::Site),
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
                BinaryOp::ArithOp(op) => {
                    questions.extend(
                        crate::arithmetic_identity::Arithmetic::lower(&bin, &lhs, &rhs, op, range)
                            .map(Self::Arithmetic),
                    );
                    if op == ArithOp::Rem {
                        questions.extend(
                            crate::manual_rem_euclid::Site::lower(&bin).map(Self::ManualRemEuclid),
                        );
                    }
                    if op == ArithOp::Div {
                        questions.extend(
                            crate::manual_div_ceil::Site::lower(&bin).map(Self::ManualDivCeil),
                        );
                    }
                },
                BinaryOp::CmpOp(CmpOp::Ord { ordering, strict }) => {
                    questions.extend(
                        crate::manual_is_multiple_of::Site::lower(&bin)
                            .map(Self::ManualIsMultipleOf),
                    );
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
                BinaryOp::LogicOp(LogicOp::And) => {
                    questions.extend(
                        crate::ordered_comparisons::Conjunction::lower(
                            lhs.clone(),
                            rhs.clone(),
                            range,
                        )
                        .map(Self::Ordered),
                    );
                    questions.extend(
                        crate::manual_range_contains::Site::lower(lhs, rhs, range, true)
                            .map(Self::ManualRangeContains),
                    );
                },
                BinaryOp::LogicOp(LogicOp::Or) => questions.extend(
                    crate::manual_range_contains::Site::lower(lhs, rhs, range, false)
                        .map(Self::ManualRangeContains),
                ),
                BinaryOp::CmpOp(CmpOp::Eq { .. }) => questions.extend(
                    crate::manual_is_multiple_of::Site::lower(&bin).map(Self::ManualIsMultipleOf),
                ),
                BinaryOp::Assignment { .. } => {},
            }
        } else if let Some(branch) = ast::IfExpr::cast(node.clone()) {
            questions.extend(
                implicit_saturating_add::Increment::lower(&branch).map(Self::SaturatingAdd),
            );
            questions.extend(crate::manual_abs_diff::Site::lower(&branch).map(Self::ManualAbsDiff));
            questions.extend(crate::manual_clamp::Site::lower(&branch).map(Self::ManualClamp));
            questions.extend(
                crate::inverted_saturating_sub::Site::lower(&branch)
                    .map(Self::InvertedSaturatingSub),
            );
            if !crate::saturating_guard::in_constant_context(node) || current_const_msrv() {
                questions.extend(
                    implicit_saturating_sub::Subtraction::lower(&branch).map(Self::SaturatingSub),
                );
            }
        } else if let Some(call) = ast::MethodCallExpr::cast(node.clone()) {
            questions.extend(crate::min_max::Site::lower(&call, node).map(Self::MinMax));
            questions.extend(
                crate::manual_saturating_arithmetic::Site::lower(&call, node)
                    .map(Self::ManualSaturatingArithmetic),
            );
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
            Self::ManualRangeContains(site) => site.range,
            Self::MinMax(site) => site.range,
            Self::ManualIsMultipleOf(site) => site.range,
            Self::ManualRemEuclid(site) => site.range,
            Self::ManualDivCeil(site) => site.range,
            Self::ManualSaturatingArithmetic(site) => site.range,
            Self::ManualAbsDiff(site) => site.range,
            Self::InvertedSaturatingSub(site) => site.range,
            Self::ManualClamp(site) => site.range,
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
            Self::ManualRangeContains(site) if enabled(&crate::manual_range_contains::LINT) => {
                site.asks()
            },
            Self::MinMax(site) if enabled(&crate::min_max::LINT) => site.asks(),
            Self::ManualIsMultipleOf(site) if enabled(&crate::manual_is_multiple_of::LINT) => {
                site.asks()
            },
            Self::ManualRemEuclid(site) if enabled(&crate::manual_rem_euclid::LINT) => site.asks(),
            Self::ManualDivCeil(site) if enabled(&crate::manual_div_ceil::LINT) => site.asks(),
            Self::ManualSaturatingArithmetic(site)
                if enabled(&crate::manual_saturating_arithmetic::LINT) =>
            {
                site.asks()
            },
            Self::ManualAbsDiff(site) if enabled(&crate::manual_abs_diff::LINT) => site.asks(),
            Self::InvertedSaturatingSub(site) if enabled(&crate::inverted_saturating_sub::LINT) => {
                site.asks()
            },
            Self::ManualClamp(site) if enabled(&crate::manual_clamp::LINT) => site.asks(),
            Self::Extreme(_)
            | Self::Overflow(_)
            | Self::Ordered(_)
            | Self::SaturatingAdd(_)
            | Self::SaturatingSub(_) => Vec::new(),
            Self::ManualRangeContains(_) => Vec::new(),
            Self::MinMax(_) => Vec::new(),
            Self::ManualIsMultipleOf(_) => Vec::new(),
            Self::ManualRemEuclid(_) => Vec::new(),
            Self::ManualDivCeil(_) => Vec::new(),
            Self::ManualSaturatingArithmetic(_) => Vec::new(),
            Self::ManualAbsDiff(_) | Self::InvertedSaturatingSub(_) => Vec::new(),
            Self::ManualClamp(_) => Vec::new(),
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
            Self::ManualRangeContains(site) => findings.extend(site.check(facts)),
            Self::MinMax(site) => findings.extend(site.check(facts)),
            Self::ManualIsMultipleOf(site) => findings.extend(site.check(facts)),
            Self::ManualRemEuclid(site) => findings.extend(site.check(facts)),
            Self::ManualDivCeil(site) => findings.extend(site.check(facts)),
            Self::ManualSaturatingArithmetic(site) => findings.extend(site.check(facts)),
            Self::ManualAbsDiff(site) => findings.extend(site.check(facts)),
            Self::InvertedSaturatingSub(site) => findings.extend(site.check(facts)),
            Self::ManualClamp(site) => findings.extend(site.check(facts)),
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

pub(crate) fn msrv_at_least(node: &SyntaxNode, minimum: (u16, u16)) -> bool {
    let Some(function) = node.ancestors().find_map(ast::Fn::cast) else {
        return true;
    };
    let requested = function.attrs().find_map(|attribute| {
        let text = attribute.syntax().text().to_string();
        let value = text.split_once("clippy::msrv")?.1.split_once('=')?.1;
        let quoted = value.trim().strip_prefix('"')?.split('"').next()?;
        let (major, minor) = quoted.split_once('.')?;
        Some((major.parse::<u16>().ok()?, minor.parse::<u16>().ok()?))
    });
    requested.is_none_or(|version| version >= minimum)
}

pub(crate) fn crate_has_feature(node: &SyntaxNode, feature: &str) -> bool {
    node.ancestors()
        .find_map(ast::SourceFile::cast)
        .is_some_and(|source| {
            source.attrs().any(|attribute| {
                let text = attribute.syntax().text().to_string();
                text.contains("feature") && text.contains(feature)
            })
        })
}

pub(crate) fn in_const_function(node: &SyntaxNode) -> bool {
    node.ancestors()
        .find_map(ast::Fn::cast)
        .is_some_and(|function| function.const_token().is_some())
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
