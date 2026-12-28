use ra_ap_syntax::{AstNode, TextRange, ast};
use whippy_candidate::Candidate;
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::blanket_clippy_restriction_lints",
    groups: &["clippy::default", "clippy::suspicious"],
    default: Level::Warn,
};

pub fn check(attr: &ast::Attr) -> Option<Candidate> {
    let Some((level, tree)) = attr.as_simple_call() else {
        return None;
    };
    if level == "allow" {
        return None;
    }
    if !matches!(level.as_str(), "warn" | "deny" | "forbid") {
        return None;
    }
    let tree = tree?;
    let range = crate::attribute_arguments::split(&tree).find_map(|argument| {
        let mut parts = argument
            .iter()
            .filter_map(|element| element.as_token())
            .filter(|token| !token.kind().is_trivia());
        let first = parts.next()?;
        let separator = parts.next()?;
        let last = parts.next()?;
        if parts.next().is_some()
            || first.text() != "clippy"
            || separator.text() != "::"
            || last.text() != "restriction"
        {
            return None;
        }
        Some(TextRange::new(first.text_range().start(), last.text_range().end()))
    })?;
    Some(Candidate {
        lint: &LINT,
        range,
        message: "`clippy::restriction` is not meant to be enabled as a group",
    })
}

#[cfg(test)]
#[path = "tests/blanket_clippy_restriction_lints.rs"]
mod tests;
