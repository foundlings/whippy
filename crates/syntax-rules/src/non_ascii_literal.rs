//! Escaped Unicode values have an ASCII spelling.
use ra_ap_syntax::{SyntaxKind, SyntaxToken};
use whippy_candidate::Candidate;
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::non_ascii_literal",
    groups: &["clippy::restriction"],
    default: Level::Allow,
};

#[must_use]
pub fn check(token: &SyntaxToken) -> Option<Candidate> {
    (matches!(token.kind(), SyntaxKind::STRING | SyntaxKind::CHAR) && !token.text().is_ascii())
        .then(|| Candidate {
            lint: &LINT,
            range: token.text_range(),
            message: "literal non-ASCII character detected",
        })
}

#[cfg(test)]
#[path = "tests/non_ascii_literal.rs"]
mod tests;
