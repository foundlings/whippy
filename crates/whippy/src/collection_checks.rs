//! Lower written collection expressions and connect each rule to its evidence.
use ra_ap_syntax::{ast, AstNode, SyntaxNode, TextRange};
use whippy_candidate::Candidate;
use whippy_evidence::{Ask, Facts};
use whippy_levels::Lint;
use whippy_resolved_rules::{
    assert_is_empty, comparison_to_empty, get_first, get_last_with_len, len_zero,
    stable_sort_primitive, unnecessary_first_then_check, unnecessary_get_then_check,
    unnecessary_min_or_max,
};

pub enum Site {
    Assertion(assert_is_empty::Site),
    EmptyComparison(comparison_to_empty::Site),
    First(get_first::Site),
    Sort(stable_sort_primitive::Site),
    Last(get_last_with_len::Site),
    Length(len_zero::Site),
    FirstThenCheck(unnecessary_first_then_check::Site),
    GetThenCheck(unnecessary_get_then_check::Site),
    MinMax(unnecessary_min_or_max::Site),
}

impl Site {
    pub fn collect(node: &SyntaxNode, sites: &mut Vec<Self>) {
        if ast::MethodCallExpr::can_cast(node.kind()) {
            let Some(call) = ast::MethodCallExpr::cast(node.clone()) else {
                return;
            };
            let Some(name) = call.name_ref() else {
                return;
            };
            match name.text() {
                "sort" => sites.extend(stable_sort_primitive::Site::lower(&call).map(Self::Sort)),
                "get" => {
                    sites.extend(get_first::Site::lower(&call, node).map(Self::First));
                    sites.extend(get_last_with_len::Site::lower(&call, node).map(Self::Last));
                },
                "is_none" | "is_some" => {
                    sites.extend(
                        unnecessary_first_then_check::Site::lower(&call).map(Self::FirstThenCheck),
                    );
                    sites.extend(
                        unnecessary_get_then_check::Site::lower(&call).map(Self::GetThenCheck),
                    );
                },
                "min" | "max" => {
                    sites.extend(unnecessary_min_or_max::Site::lower(&call, node).map(Self::MinMax))
                },
                "eq" | "ne" => {
                    sites.extend(comparison_to_empty::Site::lower(node).map(Self::EmptyComparison))
                },
                _ => {},
            }
        } else if ast::BinExpr::can_cast(node.kind()) {
            sites.extend(len_zero::Site::lower(node).map(Self::Length));
            sites.extend(comparison_to_empty::Site::lower(node).map(Self::EmptyComparison));
        } else if ast::LetExpr::can_cast(node.kind()) {
            sites.extend(comparison_to_empty::Site::lower(node).map(Self::EmptyComparison));
        } else if ast::MacroCall::can_cast(node.kind()) {
            sites.extend(assert_is_empty::Site::lower(node).map(Self::Assertion));
        }
    }

    pub fn target(&self) -> (TextRange, &'static Lint<'static>) {
        match self {
            Self::Assertion(site) => (site.range, &assert_is_empty::LINT),
            Self::EmptyComparison(site) => (site.range, &comparison_to_empty::LINT),
            Self::First(site) => (site.range, &get_first::LINT),
            Self::Sort(site) => (site.range, &stable_sort_primitive::LINT),
            Self::Last(site) => (site.range, &get_last_with_len::LINT),
            Self::Length(site) => (site.range, &len_zero::LINT),
            Self::FirstThenCheck(site) => (site.range, &unnecessary_first_then_check::LINT),
            Self::GetThenCheck(site) => (site.range, &unnecessary_get_then_check::LINT),
            Self::MinMax(site) => (site.range, &unnecessary_min_or_max::LINT),
        }
    }

    pub fn ask(&self, asks: &mut Vec<Ask>) {
        match self {
            Self::Assertion(site) => asks.push(site.ask()),
            Self::EmptyComparison(site) => asks.extend(site.asks()),
            Self::First(site) => asks.push(site.ask()),
            Self::Sort(site) => asks.push(site.ask()),
            Self::Last(site) => asks.extend(site.asks()),
            Self::Length(site) => asks.push(site.ask()),
            Self::FirstThenCheck(site) => asks.extend(site.asks()),
            Self::GetThenCheck(site) => asks.extend(site.asks()),
            Self::MinMax(site) => asks.extend(site.asks()),
        }
    }

    pub fn check(&self, facts: &Facts) -> Option<Candidate> {
        match self {
            Self::Assertion(site) => site.check(facts),
            Self::EmptyComparison(site) => site.check(facts),
            Self::First(site) => site.check(facts),
            Self::Sort(site) => site.check(facts),
            Self::Last(site) => site.check(facts),
            Self::Length(site) => site.check(facts),
            Self::FirstThenCheck(site) => site.check(facts),
            Self::GetThenCheck(site) => site.check(facts),
            Self::MinMax(site) => site.check(facts),
        }
    }
}
