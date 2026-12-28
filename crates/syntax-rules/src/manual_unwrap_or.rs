//! Replace a direct `Option` match with `Option::unwrap_or`.
use crate::{maybe_flow_support as support, pattern_sites::holds};
use ra_ap_syntax::{AstNode, SyntaxNode, TextRange, ast};
use whippy_candidate::Candidate;
use whippy_evidence::{Answer, Ask, Facts, StandardVariant, Want};
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::manual_unwrap_or",
    groups: &["clippy::complexity", "clippy::default"],
    default: Level::Warn,
};

pub struct Site {
    pub range: TextRange,
    some: Ask,
    none: Ask,
    default_fallback: bool,
    before_adjustment: Ask,
    after_adjustment: Ask,
    some_type: Ask,
    none_type: Ask,
}

impl Site {
    #[must_use]
    pub fn lower(node: &SyntaxNode) -> Option<Self> {
        if crate::constant_context::contains(node) {
            return None;
        }
        let matching = ast::MatchExpr::cast(node.clone())?;
        let (first, second) = support::two_arms(&matching)?;
        let first_pattern = first.pat()?;
        let second_pattern = second.pat()?;
        let first_body = support::plain_expr(first.expr()?)?;
        let second_body = support::plain_expr(second.expr()?)?;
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
        let (name, some) = support::unwrapped_binding(&some_pattern, "Some")?;
        let ast::Expr::Literal(_) = none_body else {
            return None;
        };
        if !support::same_written_name(&some_body, &name) {
            return None;
        }
        let default_fallback = support::simple_default_literal(&none_body);
        Some(Self {
            range: support::match_range(&matching)?,
            some,
            none: support::variant(&none_pattern, StandardVariant::OptionNone),
            default_fallback,
            before_adjustment: crate::pattern_sites::ask(&matching, Want::Type),
            after_adjustment: crate::pattern_sites::ask(&matching, Want::Receiver),
            some_type: crate::pattern_sites::ask(&some_body, Want::Type),
            none_type: crate::pattern_sites::ask(&none_body, Want::Type),
        })
    }

    pub fn questions(&self) -> impl Iterator<Item = Ask> {
        [
            self.some,
            self.none,
            self.before_adjustment,
            self.after_adjustment,
            self.some_type,
            self.none_type,
        ]
        .into_iter()
    }

    #[must_use]
    pub fn check(&self, facts: &Facts, default_lint_enabled: bool) -> Option<Candidate> {
        if (self.default_fallback && default_lint_enabled)
            || ![self.some, self.none]
                .into_iter()
                .all(|ask| holds(facts, ask))
            || !same_adjusted_type(facts, self.before_adjustment, self.after_adjustment)
            || !same_branch_type(facts, self.some_type, self.none_type)
        {
            return None;
        }
        Some(Candidate {
            lint: &LINT,
            range: self.range,
            message: "this pattern reimplements `Option::unwrap_or`",
        })
    }
}

fn same_branch_type(facts: &Facts, some: Ask, none: Ask) -> bool {
    matches!(
        (facts.answer(some.span, some.want), facts.answer(none.span, none.want)),
        (Some(Answer::Type(some)), Some(Answer::Type(none))) if some == none
    )
}

fn same_adjusted_type(facts: &Facts, before: Ask, after: Ask) -> bool {
    matches!(
        (facts.answer(before.span, before.want), facts.answer(after.span, after.want)),
        (Some(Answer::Type(before)), Some(Answer::Type(after))) if before == after
    )
}

#[cfg(test)]
#[path = "tests/manual_unwrap_or.rs"]
mod tests;
