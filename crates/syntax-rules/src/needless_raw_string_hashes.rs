//! An embedded quote needs one more delimiter hash than the run following it.
use crate::literal_spelling::Raw;
use ra_ap_syntax::SyntaxToken;
use whippy_candidate::Candidate;
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::needless_raw_string_hashes",
    groups: &["clippy::pedantic"],
    default: Level::Allow,
};

#[must_use]
pub fn check(token: &SyntaxToken) -> Option<Hashes> {
    let raw = Raw::from_token(token)?;
    if raw.hashes == 0 {
        return None;
    }
    let required = raw
        .content
        .split('"')
        .skip(1)
        .map(|suffix| {
            suffix
                .bytes()
                .take_while(|byte| *byte == b'#')
                .count()
                .saturating_add(1)
        })
        .max()
        .unwrap_or(0);
    (required < raw.hashes).then(|| Hashes {
        range: token.text_range(),
        spelling: if raw.needs_raw() {
            Spelling::NeedsRaw
        } else {
            Spelling::CanCook
        },
    })
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Spelling {
    NeedsRaw,
    CanCook,
}

pub struct Hashes {
    pub range: ra_ap_syntax::TextRange,
    pub spelling: Spelling,
}

impl Hashes {
    #[must_use]
    pub fn candidate(&self) -> Candidate {
        Candidate {
            lint: &LINT,
            range: self.range,
            message: "unnecessary hashes around raw string literal",
        }
    }
}

#[cfg(test)]
#[path = "tests/needless_raw_string_hashes.rs"]
mod tests;
