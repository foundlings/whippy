//! Check the spelling of ordinary strings and characters for the three flagged codepoints.
use ra_ap_syntax::{SyntaxKind, SyntaxToken};
use whippy_candidate::Candidate;
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::invisible_characters",
    groups: &["clippy::all", "clippy::correctness", "clippy::default"],
    default: Level::Deny,
};

#[must_use]
pub fn check(token: &SyntaxToken) -> Option<Candidate> {
    (matches!(token.kind(), SyntaxKind::STRING | SyntaxKind::CHAR)
        && token.text().contains(['\u{ad}', '\u{200b}', '\u{2060}']))
    .then(|| Candidate {
        lint: &LINT,
        range: token.text_range(),
        message: "invisible character detected",
    })
}

#[cfg(test)]
#[path = "tests/invisible_characters.rs"]
mod tests;
