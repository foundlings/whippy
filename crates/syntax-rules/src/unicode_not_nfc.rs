//! Test the written spelling so an ASCII escape stays quiet.
use ra_ap_syntax::{SyntaxKind, SyntaxToken};
use whippy_candidate::Candidate;
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::unicode_not_nfc",
    groups: &["clippy::pedantic"],
    default: Level::Allow,
};

#[must_use]
pub fn check(token: &SyntaxToken) -> Option<Candidate> {
    let text = token.text();
    if !matches!(token.kind(), SyntaxKind::STRING | SyntaxKind::CHAR)
        || text.is_ascii()
        || unicode_normalization::is_nfc(text)
    {
        return None;
    }
    Some(Candidate {
        lint: &LINT,
        range: token.text_range(),
        message: "non-NFC Unicode sequence detected",
    })
}

#[cfg(test)]
#[path = "tests/unicode_not_nfc.rs"]
mod tests;
