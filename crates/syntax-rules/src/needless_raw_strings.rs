//! A raw string that needs neither quote nor backslash escaping can be cooked.
use crate::literal_spelling::Raw;
use ra_ap_syntax::SyntaxToken;
use whippy_candidate::Candidate;
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::needless_raw_strings",
    groups: &["clippy::restriction"],
    default: Level::Allow,
};

#[must_use]
pub fn check(token: &SyntaxToken) -> Option<Candidate> {
    let raw = Raw::from_token(token)?;
    (!raw.needs_raw()).then(|| Candidate {
        lint: &LINT,
        range: token.text_range(),
        message: "unnecessary raw string literal",
    })
}

#[cfg(test)]
#[path = "tests/needless_raw_strings.rs"]
mod tests;
