//! A wildcard covers every alternative of a match arm for an exhaustive type.
use crate::pattern_sites::{ask, holds, unparenthesized};
use ra_ap_syntax::{AstNode, SyntaxNode, TextRange, ast};
use whippy_candidate::Candidate;
use whippy_evidence::{Ask, Facts, Want};
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::wildcard_in_or_patterns",
    groups: &["clippy::complexity", "clippy::all", "clippy::default"],
    default: Level::Warn,
};

pub struct WildcardArm {
    pub range: TextRange,
    exhaustive: Ask,
}

impl WildcardArm {
    #[must_use]
    pub fn lower(node: &SyntaxNode) -> Option<Self> {
        let arm = ast::MatchArm::cast(node.clone())?;
        let ast::Pat::OrPat(pattern) = unparenthesized(arm.pat()?)? else {
            return None;
        };
        if pattern.pats().count() < 2
            || !pattern
                .pats()
                .any(|pat| matches!(unparenthesized(pat), Some(ast::Pat::WildcardPat(_))))
        {
            return None;
        }
        let matching = ast::MatchExpr::cast(node.parent()?.parent()?)?;
        Some(Self {
            range: pattern.syntax().text_range(),
            exhaustive: ask(&matching.expr()?, Want::ExhaustiveType),
        })
    }

    #[must_use]
    pub fn question(&self) -> Ask {
        self.exhaustive
    }

    #[must_use]
    pub fn check(&self, facts: &Facts) -> Option<Candidate> {
        holds(facts, self.exhaustive).then_some(Candidate {
            lint: &LINT,
            range: self.range,
            message: "wildcard pattern covers any other pattern as it will match anyway",
        })
    }
}

#[cfg(test)]
#[path = "tests/wildcard_in_or_patterns.rs"]
mod tests;
