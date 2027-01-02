//! Shared lowering and evidence requests for written primitive operators.
use ra_ap_syntax::{
    AstNode, SyntaxNode, TextRange,
    ast::{self, ArithOp, BinaryOp, CmpOp, Expr, HasAttrs, LogicOp, Ordering},
};
use whippy_candidate::Candidate;
use whippy_evidence::{Ask, Facts};
use whippy_levels::Lint;

use crate::{manual_clamp::BoundOrder, operator_value::strip};
use crate::{
    absurd_extreme_comparisons, implicit_saturating_add, implicit_saturating_sub,
    impossible_comparisons, invalid_upcast_comparisons, panicking_overflow_checks,
    redundant_comparisons,
};

pub enum Site {
    Arithmetic(crate::arithmetic_identity::Arithmetic),
    Extreme(absurd_extreme_comparisons::Comparison),
    Widening(invalid_upcast_comparisons::Comparison),
    Overflow(panicking_overflow_checks::Comparison),
    Ordered(crate::ordered_comparisons::Conjunction),
    SaturatingAdd(implicit_saturating_add::Increment),
    SaturatingSub(implicit_saturating_sub::Subtraction),
    ManualRangeContains(crate::manual_range_contains::Site),
    MinMax(crate::min_max::Site),
    ManualIsMultipleOf(crate::manual_is_multiple_of::Site),
    ManualIsPowerOfTwo(crate::manual_is_power_of_two::Site),
    ManualRemEuclid(crate::manual_rem_euclid::Site),
    ManualDivCeil(crate::manual_div_ceil::Site),
    ManualMidpoint(crate::manual_midpoint::Site),
    ModuloArithmetic(crate::modulo_arithmetic::Site),
    ManualSaturatingArithmetic(crate::manual_saturating_arithmetic::Site),
    ManualAbsDiff(crate::manual_abs_diff::Site),
    InvertedSaturatingSub(crate::inverted_saturating_sub::Site),
    ManualClamp(crate::manual_clamp::Site),
    FreeClamp(crate::manual_clamp::FreeCalls),
    FloatClamp(crate::manual_clamp::FloatSite),
    IntegerDivisionRemainder(crate::integer_division_remainder_used::Operation),
}

impl Site {
    pub fn identity_edit(&self, facts: &Facts) -> Option<crate::SourceEdit> {
        match self {
            Self::Arithmetic(site) => site.identity_edit(facts),
            _ => None,
        }
    }

    pub fn midpoint_edit(&self, facts: &Facts) -> Option<crate::SourceEdit> {
        match self {
            Self::ManualMidpoint(site) => site.edit(facts),
            _ => None,
        }
    }

    pub fn power_of_two_edit(&self) -> Option<crate::SourceEdit> {
        match self {
            Self::ManualIsPowerOfTwo(site) => Some(site.edit()),
            _ => None,
        }
    }

    /// Whether package and configuration MSRV settings permit this operator lint.
    #[must_use]
    pub fn supports_msrv(&self, configured: Option<&str>, manifest: Option<(u64, u64)>) -> bool {
        match self {
            Self::ManualDivCeil(site) => site.supports_msrv(configured, manifest),
            Self::ManualMidpoint(site) => site.supports_msrv(configured, manifest),
            Self::ManualIsPowerOfTwo(site) => site.supports_msrv(configured, manifest),
            _ => true,
        }
    }

    pub fn literal_macro_target(
        &self,
        enabled: impl Fn(TextRange, &'static Lint<'static>) -> bool,
    ) -> Option<TextRange> {
        match self {
            Self::ManualDivCeil(site) if enabled(self.range(), &crate::manual_div_ceil::LINT) => {
                site.literal_macro_target()
            },
            _ => None,
        }
    }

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
            if let Some(site) = crate::integer_division_remainder_used::Operation::lower(node) {
                questions.push(Self::IntegerDivisionRemainder(site));
            }
            if let BinaryOp::CmpOp(comparison) = op {
                questions.extend(
                    invalid_upcast_comparisons::Comparison::lower(&lhs, &rhs, comparison, range)
                        .map(Self::Widening),
                );
            }
            match op {
                BinaryOp::ArithOp(op) => {
                    questions.extend(
                        crate::arithmetic_identity::Arithmetic::lower(&bin, &lhs, &rhs, op, range)
                            .map(Self::Arithmetic),
                    );
                    if op == ArithOp::Rem {
                        questions.push(Self::ModuloArithmetic(
                            crate::modulo_arithmetic::Site::lower(&bin, &lhs, &rhs),
                        ));
                        questions.extend(
                            crate::manual_rem_euclid::Site::lower(&bin).map(Self::ManualRemEuclid),
                        );
                    }
                    if op == ArithOp::Div {
                        questions.extend(
                            crate::manual_div_ceil::Site::lower(&bin).map(Self::ManualDivCeil),
                        );
                    }
                    questions.extend(
                        crate::manual_midpoint::Site::lower(&bin).map(Self::ManualMidpoint),
                    );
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
                        bin.lhs()
                            .zip(bin.rhs())
                            .and_then(|(lhs, rhs)| {
                                crate::manual_range_contains::Site::lower(lhs, rhs, range, true)
                            })
                            .map(Self::ManualRangeContains),
                    );
                },
                BinaryOp::LogicOp(LogicOp::Or) => questions.extend(
                    bin.lhs()
                        .zip(bin.rhs())
                        .and_then(|(lhs, rhs)| {
                            crate::manual_range_contains::Site::lower(lhs, rhs, range, false)
                        })
                        .map(Self::ManualRangeContains),
                ),
                BinaryOp::CmpOp(CmpOp::Eq { .. }) => {
                    questions.extend(
                        crate::manual_is_multiple_of::Site::lower(&bin)
                            .map(Self::ManualIsMultipleOf),
                    );
                    questions.extend(
                        crate::manual_is_power_of_two::Site::lower(&bin)
                            .map(Self::ManualIsPowerOfTwo),
                    );
                },
                BinaryOp::Assignment {
                    op: Some(ArithOp::Rem),
                } => {
                    questions.push(Self::ModuloArithmetic(
                        crate::modulo_arithmetic::Site::lower(&bin, &lhs, &rhs),
                    ));
                },
                BinaryOp::Assignment { .. } => {},
            }
        } else if let Some(value) = ast::MatchExpr::cast(node.clone()) {
            questions.extend(crate::manual_clamp::Site::guarded(&value).map(Self::ManualClamp));
        } else if let Some(branch) = ast::IfExpr::cast(node.clone()) {
            questions.extend(
                implicit_saturating_add::Increment::lower(&branch).map(Self::SaturatingAdd),
            );
            questions.extend(crate::manual_abs_diff::Site::lower(&branch).map(Self::ManualAbsDiff));
            questions.extend(crate::manual_clamp::FloatSite::branch(&branch).map(Self::FloatClamp));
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
            questions.extend(crate::manual_clamp::Site::methods(&call).map(Self::ManualClamp));
            questions.extend(
                crate::manual_saturating_arithmetic::Site::lower(&call, node)
                    .map(Self::ManualSaturatingArithmetic),
            );
        } else if let Some(call) = ast::CallExpr::cast(node.clone()) {
            questions.extend(crate::min_max::Site::free(&call, node).map(Self::MinMax));
            questions.extend(crate::manual_clamp::FloatSite::calls(&call).map(Self::FloatClamp));
            questions.extend(
                crate::manual_clamp::FreeCalls::lower(&call)
                    .into_iter()
                    .map(Self::FreeClamp),
            );
        }
    }

    fn range(&self) -> TextRange {
        match self {
            Self::Arithmetic(site) => site.range,
            Self::Extreme(site) => site.range,
            Self::Widening(site) => site.range,
            Self::Overflow(site) => site.range,
            Self::Ordered(site) => site.range,
            Self::SaturatingAdd(site) => site.range,
            Self::SaturatingSub(site) => site.range,
            Self::ManualRangeContains(site) => site.range,
            Self::MinMax(site) => site.range,
            Self::ManualIsMultipleOf(site) => site.range,
            Self::ManualIsPowerOfTwo(site) => site.range,
            Self::ManualRemEuclid(site) => site.range,
            Self::ManualDivCeil(site) => site.range,
            Self::ManualMidpoint(site) => site.range,
            Self::ModuloArithmetic(site) => site.range,
            Self::ManualSaturatingArithmetic(site) => site.range,
            Self::ManualAbsDiff(site) => site.range,
            Self::InvertedSaturatingSub(site) => site.range,
            Self::ManualClamp(site) => site.range,
            Self::FloatClamp(site) => site.range,
            Self::FreeClamp(site) => site.range,
            Self::IntegerDivisionRemainder(site) => site.range,
        }
    }

    pub fn asks(&self, enabled: impl Fn(TextRange, &'static Lint<'static>) -> bool) -> Vec<Ask> {
        let enabled = |lint| enabled(self.range(), lint);
        match self {
            Self::Arithmetic(site) => site.asks(enabled),
            Self::Extreme(site) if enabled(&absurd_extreme_comparisons::LINT) => site.asks(),
            Self::Widening(site) if enabled(&invalid_upcast_comparisons::LINT) => site.asks(),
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
            Self::ManualIsPowerOfTwo(site) if enabled(&crate::manual_is_power_of_two::LINT) => {
                site.asks()
            },
            Self::ManualRemEuclid(site) if enabled(&crate::manual_rem_euclid::LINT) => site.asks(),
            Self::ModuloArithmetic(site) if enabled(&crate::modulo_arithmetic::LINT) => site.asks(),
            Self::ManualDivCeil(site) if enabled(&crate::manual_div_ceil::LINT) => site.asks(),
            Self::ManualMidpoint(site) if enabled(&crate::manual_midpoint::LINT) => site.asks(),
            Self::ManualSaturatingArithmetic(site)
                if enabled(&crate::manual_saturating_arithmetic::LINT) =>
            {
                site.asks()
            },
            Self::ManualAbsDiff(site) if enabled(&crate::manual_abs_diff::LINT) => site.asks(),
            Self::InvertedSaturatingSub(site) if enabled(&crate::inverted_saturating_sub::LINT) => {
                site.asks()
            },
            Self::FloatClamp(site) if enabled(&crate::manual_clamp::LINT) => vec![site.ask],
            Self::FreeClamp(site) if enabled(&crate::manual_clamp::LINT) => site.asks(),
            Self::IntegerDivisionRemainder(site)
                if enabled(&crate::integer_division_remainder_used::LINT) =>
            {
                site.asks().into_iter().collect()
            },
            Self::ManualClamp(site) if enabled(&crate::manual_clamp::LINT) => site.asks(),
            Self::Extreme(_)
            | Self::Widening(_)
            | Self::Overflow(_)
            | Self::Ordered(_)
            | Self::SaturatingAdd(_)
            | Self::SaturatingSub(_)
            | Self::ManualRangeContains(_)
            | Self::MinMax(_)
            | Self::ManualIsMultipleOf(_)
            | Self::ManualIsPowerOfTwo(_)
            | Self::ManualRemEuclid(_)
            | Self::ManualDivCeil(_)
            | Self::ManualMidpoint(_)
            | Self::ModuloArithmetic(_)
            | Self::ManualSaturatingArithmetic(_)
            | Self::ManualAbsDiff(_)
            | Self::InvertedSaturatingSub(_)
            | Self::ManualClamp(_)
            | Self::FloatClamp(_)
            | Self::FreeClamp(_) => Vec::new(),
            Self::IntegerDivisionRemainder(_) => Vec::new(),
        }
    }

    #[must_use]
    pub fn check(
        &self,
        facts: &Facts,
        clamp_bound_order: BoundOrder,
        allow_comparison_to_zero: bool,
        configured_msrv: Option<&str>,
        manifest_msrv: Option<(u64, u64)>,
    ) -> std::vec::IntoIter<Candidate> {
        let mut findings = Vec::new();
        match self {
            Self::Arithmetic(site) => site.check(facts, &mut findings),
            Self::Extreme(site) => findings.extend(site.check(facts)),
            Self::Widening(site) => findings.extend(site.check(facts)),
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
            Self::ManualIsPowerOfTwo(site) => findings.extend(site.check(facts)),
            Self::ManualRemEuclid(site) => findings.extend(site.check(facts)),
            Self::ManualDivCeil(site) => findings.extend(site.check(facts)),
            Self::ManualMidpoint(site) => {
                findings.extend(site.check(facts, configured_msrv, manifest_msrv))
            },
            Self::ModuloArithmetic(site) => {
                findings.extend(site.check(facts, allow_comparison_to_zero))
            },
            Self::ManualSaturatingArithmetic(site) => findings.extend(site.check(facts)),
            Self::ManualAbsDiff(site) => findings.extend(site.check(facts)),
            Self::InvertedSaturatingSub(site) => findings.extend(site.check(facts)),
            Self::ManualClamp(site) => findings.extend(site.check(facts, clamp_bound_order)),
            Self::FloatClamp(site) => findings.extend(site.check(facts, clamp_bound_order)),
            Self::FreeClamp(site) => findings.extend(site.check(facts, clamp_bound_order)),
            Self::IntegerDivisionRemainder(site) => findings.extend(site.check(facts)),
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
