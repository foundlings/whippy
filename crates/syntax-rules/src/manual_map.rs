//! Replace a direct `Option` branch with `Option::map`.
use crate::{maybe_flow_support as support, pattern_sites::holds};
use ra_ap_syntax::{AstNode, SyntaxNode, TextRange, ast};
use whippy_candidate::Candidate;
use whippy_evidence::{Ask, Facts, StandardVariant};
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
}

impl Site {
    #[must_use]
    pub fn lower(node: &SyntaxNode) -> Option<Self> {
        let matching = ast::MatchExpr::cast(node.clone())?;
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
        let some_pattern =
            support::single_variant(&some_pattern, "Some", StandardVariant::OptionSome)?;
        Some(Self {
            range: support::match_range(&matching)?,
            some_pattern,
            none_pattern: support::variant(&none_pattern, StandardVariant::OptionNone),
            some_result: support::constructor_ask(&some_body, "Some")?,
            none_result: support::unit_variant_ask(&none_body, "None")?,
        })
    }

    pub fn questions(&self) -> impl Iterator<Item = Ask> {
        [
            self.some_pattern,
            self.none_pattern,
            self.some_result,
            self.none_result,
        ]
        .into_iter()
    }

    #[must_use]
    pub fn check(&self, facts: &Facts) -> Option<Candidate> {
        if !self.questions().all(|ask| holds(facts, ask)) {
            return None;
        }
        Some(Candidate {
            lint: &LINT,
            range: self.range,
            message: "manual implementation of `Option::map`",
        })
    }
}

#[cfg(test)]
#[path = "tests/manual_map.rs"]
mod tests;
