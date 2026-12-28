use ra_ap_syntax::{AstNode, TextRange, ast::IdentPat, ast::Pat};
use whippy_candidate::Candidate;
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::redundant_pattern",
    groups: &["clippy::style", "clippy::all"],
    default: Level::Warn,
};

#[must_use]
pub fn check(binding: &IdentPat) -> Option<Candidate> {
    let Pat::WildcardPat(wildcard) = binding.pat()? else {
        return None;
    };
    binding.at_token()?;
    let range = TextRange::new(
        crate::item_span(binding.syntax())?.start(),
        wildcard.syntax().text_range().end(),
    );
    Some(Candidate {
        lint: &LINT,
        range,
        message: "the wildcard after this binding is redundant",
    })
}

#[cfg(test)]
#[path = "tests/redundant_pattern.rs"]
mod tests;
