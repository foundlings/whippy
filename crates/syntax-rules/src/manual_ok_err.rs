//! Replace a direct Result-to-Option match with `Result::ok`.
use crate::{maybe_flow_support as support, pattern_sites::holds};
use ra_ap_syntax::{AstNode, SyntaxNode, TextRange, ast};
use whippy_candidate::Candidate;
use whippy_evidence::{Ask, Facts, StandardVariant};
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::manual_ok_err",
    groups: &["clippy::complexity", "clippy::default"],
    default: Level::Warn,
};

pub struct Site {
    pub range: TextRange,
    ok_pattern: Ask,
    err_pattern: Ask,
    some_result: Ask,
    none_result: Ask,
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
        let (ok_pattern, ok_body, err_pattern, err_body) =
            if support::is_variant_name(&first_pattern, "Ok")
                && support::is_variant_name(&second_pattern, "Err")
            {
                (first_pattern, first_body, second_pattern, second_body)
            } else if support::is_variant_name(&second_pattern, "Ok")
                && support::is_variant_name(&first_pattern, "Err")
            {
                (second_pattern, second_body, first_pattern, first_body)
            } else {
                return None;
            };
        let (name, ok_pattern) = support::unwrapped_binding(&ok_pattern, "Ok")?;
        let err_pattern = support::single_variant(&err_pattern, "Err", StandardVariant::ResultErr)?;
        let mapped = support::plain_expr(support::constructor_argument(&ok_body, "Some")?)?;
        if !support::same_written_name(&mapped, &name) {
            return None;
        }
        let some_result = support::constructor_ask(&ok_body, "Some")?;
        let none_result = support::unit_variant_ask(&err_body, "None")?;
        Some(Self {
            range: support::match_range(&matching)?,
            ok_pattern,
            err_pattern,
            some_result,
            none_result,
        })
    }

    pub fn questions(&self) -> impl Iterator<Item = Ask> {
        [
            self.ok_pattern,
            self.err_pattern,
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
            message: "manual implementation of `Result::ok`",
        })
    }
}

#[cfg(test)]
#[path = "tests/manual_ok_err.rs"]
mod tests;
