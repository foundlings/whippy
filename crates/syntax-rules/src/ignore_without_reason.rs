use ra_ap_syntax::{AstNode, ast};
use whippy_candidate::Candidate;
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::ignore_without_reason",
    groups: &["clippy::pedantic"],
    default: Level::Allow,
};

#[must_use]
pub fn check(attr: &ast::Attr) -> Option<Candidate> {
    (attr.as_simple_atom()?.as_str() == "ignore").then_some(Candidate {
        lint: &LINT,
        range: attr.syntax().text_range(),
        message: "`#[ignore]` without reason",
    })
}

#[cfg(test)]
#[path = "tests/ignore_without_reason.rs"]
mod tests;
