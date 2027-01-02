use std::collections::HashSet;

use ra_ap_syntax::{SyntaxKind, SyntaxToken};
use unicode_script::{Script, UnicodeScript as _};
use unicode_normalization::UnicodeNormalization as _;
use whippy_candidate::Candidate;
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::disallowed_script_idents",
    groups: &["clippy::restriction"],
    default: Level::Allow,
};

#[derive(Default)]
pub struct Identifiers {
    observed: HashSet<String>,
}

impl Identifiers {
    pub fn observe(&mut self, token: &SyntaxToken) -> Option<(Candidate, String)> {
        if token.kind() != SyntaxKind::IDENT {
            return None;
        }
        let written = token.text();
        if written.is_ascii() {
            return None;
        }

        let identifier = written.strip_prefix("r#").unwrap_or(written);
        let normalized: String = identifier.nfc().collect();
        if !self.observed.insert(normalized) {
            return None;
        }

        let script = identifier
            .chars()
            .filter(|character| !character.is_ascii())
            .flat_map(|character| character.script_extension().iter())
            .find(|script| !matches!(script, Script::Latin | Script::Common | Script::Inherited));
        let script = script?;
        let name = script.full_name();
        Some((
            Candidate {
                lint: &LINT,
                range: token.text_range(),
                message: "identifier uses a disallowed Unicode script",
            },
            format!(
                "identifier `{identifier}` has a Unicode script that is not allowed by configuration: {name}"
            ),
        ))
    }
}

#[cfg(test)]
#[path = "tests/disallowed_script_idents.rs"]
mod tests;
