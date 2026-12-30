use ra_ap_syntax::{TextRange, ast};
use whippy_candidate::Candidate;
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::blanket_clippy_restriction_lints",
    groups: &["clippy::default", "clippy::suspicious"],
    default: Level::Warn,
};

#[must_use]
pub fn check(attr: &ast::Attr) -> Option<Candidate> {
    let (level, tree) = attr.as_simple_call()?;
    if level == "allow" {
        return None;
    }
    if !matches!(level.as_str(), "warn" | "deny" | "forbid" | "expect") {
        return None;
    }
    let range = crate::attribute_arguments::split(&tree).find_map(|argument| {
        let tokens: Vec<_> = argument
            .iter()
            .filter_map(|element| element.as_token())
            .filter(|token| !token.kind().is_trivia())
            .collect();
        let pieces: Vec<_> = tokens.iter().map(|token| token.text()).collect();
        if !matches!(
            pieces.as_slice(),
            ["clippy", "::", "restriction"] | ["clippy", ":", ":", "restriction"]
        ) {
            return None;
        }
        let first = tokens.first()?;
        let last = tokens.last()?;
        Some(TextRange::new(
            first.text_range().start(),
            last.text_range().end(),
        ))
    })?;
    Some(notice(range))
}

#[must_use]
pub fn configured_notice() -> Candidate {
    notice(TextRange::empty(0.into()))
}

fn notice(range: TextRange) -> Candidate {
    Candidate {
        lint: &LINT,
        range,
        message: "`clippy::restriction` is not meant to be enabled as a group",
    }
}

#[cfg(test)]
#[path = "tests/blanket_clippy_restriction_lints.rs"]
mod tests;
