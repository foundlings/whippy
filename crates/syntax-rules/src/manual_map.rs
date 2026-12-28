//! Replace a direct `Option` branch with `Option::map`.
use crate::{maybe_flow_support as support, pattern_sites::holds};
use ra_ap_syntax::{AstNode, SyntaxNode, TextRange, ast};
use whippy_candidate::Candidate;
use whippy_evidence::{Answer, Ask, Facts, StandardVariant, Want};
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::manual_map",
    groups: &["clippy::default", "clippy::style"],
    default: Level::Warn,
};

pub struct Site {
    pub range: TextRange,
    some_pattern: Ask,
    none_pattern: Ask,
    some_result: Ask,
    none_result: Ask,
    before_adjustment: Ask,
    after_adjustment: Ask,
    unit_result: Ask,
    unadjusted_values: Vec<Ask>,
}

impl Site {
    #[must_use]
    pub fn lower(node: &SyntaxNode) -> Option<Self> {
        let matching = ast::MatchExpr::cast(node.clone())?;
        if crate::constant_context::contains(matching.syntax()) {
            return None;
        }
        let (first, second) = support::two_arms(&matching)?;
        let first_pattern = first.pat()?;
        let second_pattern = second.pat()?;
        let first_body = first.expr()?;
        let second_body = second.expr()?;
        let (some_pattern, some_body, none_pattern, none_body) =
            if support::is_variant_name(&first_pattern, "Some")
                && support::is_variant_name(&second_pattern, "None")
            {
                (first_pattern, first_body, second_pattern, second_body)
            } else if support::is_variant_name(&second_pattern, "Some")
                && support::is_variant_name(&first_pattern, "None")
            {
                (second_pattern, second_body, first_pattern, first_body)
            } else {
                return None;
            };
        if !simple_some_pattern(&some_pattern) {
            return None;
        }
        let some_pattern =
            support::single_variant(&some_pattern, "Some", StandardVariant::OptionSome)?;
        let mapped = support::constructor_argument(&some_body, "Some")?;
        if !simple_map_value(&mapped) || has_control_transfer(&mapped) {
            return None;
        }
        let unadjusted_values = mapped
            .syntax()
            .descendants()
            .filter_map(|node| ast::Expr::cast(node).map(|expression| {
                crate::pattern_sites::ask(&expression, Want::UnadjustedExpression)
            }))
            .collect();
        Some(Self {
            range: support::match_range(&matching)?,
            some_pattern,
            none_pattern: support::variant(&none_pattern, StandardVariant::OptionNone),
            some_result: support::constructor_ask(&some_body, "Some")?,
            none_result: support::unit_variant_ask(&none_body, "None")?,
            before_adjustment: crate::pattern_sites::ask(&matching, Want::Type),
            after_adjustment: crate::pattern_sites::ask(&matching, Want::Receiver),
            unit_result: crate::pattern_sites::ask(&mapped, Want::Unit),
            unadjusted_values,
        })
    }

    pub fn questions(&self) -> impl Iterator<Item = Ask> {
        [
            self.some_pattern,
            self.none_pattern,
            self.some_result,
            self.none_result,
            self.before_adjustment,
            self.after_adjustment,
            self.unit_result,
        ]
        .into_iter()
        .chain(self.unadjusted_values.iter().copied())
    }

    #[must_use]
    pub fn check(&self, facts: &Facts) -> Option<Candidate> {
        if ![
            self.some_pattern,
            self.none_pattern,
            self.some_result,
            self.none_result,
        ]
        .into_iter()
        .all(|ask| holds(facts, ask))
            || !same_adjusted_type(facts, self.before_adjustment, self.after_adjustment)
            || facts.answer(self.unit_result.span, self.unit_result.want)
                != Some(&Answer::Holds(false))
            || !self
                .unadjusted_values
                .iter()
                .all(|ask| crate::pattern_sites::holds(facts, *ask))
        {
            return None;
        }
        Some(Candidate {
            lint: &LINT,
            range: self.range,
            message: "manual implementation of `Option::map`",
        })
    }
}

fn same_adjusted_type(facts: &Facts, before: Ask, after: Ask) -> bool {
    matches!(
        (facts.answer(before.span, before.want), facts.answer(after.span, after.want)),
        (Some(Answer::Type(before)), Some(Answer::Type(after))) if before == after
    )
}

fn simple_some_pattern(pattern: &ast::Pat) -> bool {
    let Some(ast::Pat::TupleStructPat(tuple)) =
        crate::pattern_sites::unparenthesized(pattern.clone())
    else {
        return false;
    };
    let mut fields = tuple.fields();
    let Some(field) = fields.next() else {
        return false;
    };
    if fields.next().is_some() {
        return false;
    }
    match crate::pattern_sites::unparenthesized(field) {
        Some(ast::Pat::IdentPat(binding)) => {
            binding.pat().is_none()
                && binding.ref_token().is_none()
                && binding.mut_token().is_none()
        },
        Some(ast::Pat::WildcardPat(_)) => true,
        _ => false,
    }
}

fn simple_map_value(expression: &ast::Expr) -> bool {
    matches!(
        expression,
        ast::Expr::PathExpr(_)
            | ast::Expr::Literal(_)
            | ast::Expr::BinExpr(_)
            | ast::Expr::PrefixExpr(_)
            | ast::Expr::CallExpr(_)
            | ast::Expr::MethodCallExpr(_)
            | ast::Expr::IndexExpr(_)
    )
}

fn has_control_transfer(expression: &ast::Expr) -> bool {
    expression.syntax().descendants().any(|node| {
        ast::Expr::cast(node).is_some_and(|expression| {
            matches!(
                expression,
                ast::Expr::TryExpr(_)
                    | ast::Expr::ReturnExpr(_)
                    | ast::Expr::BreakExpr(_)
                    | ast::Expr::ContinueExpr(_)
                    | ast::Expr::AwaitExpr(_)
            )
        })
    })
}

#[cfg(test)]
#[path = "tests/manual_map.rs"]
mod tests;
