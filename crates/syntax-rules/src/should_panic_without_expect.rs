use ra_ap_syntax::{AstNode, ast};
use whippy_candidate::Candidate;
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::should_panic_without_expect",
    groups: &["clippy::pedantic"],
    default: Level::Allow,
};

#[must_use]
pub fn check(attr: &ast::Attr) -> Option<Candidate> {
    (attr.as_simple_atom()?.as_str() == "should_panic").then_some(Candidate {
        lint: &LINT,
        range: attr.syntax().text_range(),
        message: "#[should_panic] attribute without a reason",
    })
}

#[cfg(test)]
#[path = "tests/should_panic_without_expect.rs"]
mod tests;
