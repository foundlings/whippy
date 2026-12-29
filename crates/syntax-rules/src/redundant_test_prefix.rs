//! Written test functions with a redundant name prefix.
use ra_ap_syntax::{
    AstNode,
    ast::{self, HasAttrs, HasName},
};
use whippy_candidate::Candidate;
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::redundant_test_prefix",
    groups: &["clippy::restriction"],
    default: Level::Allow,
};

#[must_use]
pub fn check(function: &ast::Fn) -> Option<Candidate> {
    let name = function.name()?;
    if !name.text().trim_start_matches("r#").starts_with("test_")
        || function
            .syntax()
            .parent()
            .is_some_and(|parent| ast::AssocItemList::can_cast(parent.kind()))
        || !function
            .attrs()
            .any(|attr| attr.simple_name().as_deref() == Some("test"))
    {
        return None;
    }
    Some(Candidate {
        lint: &LINT,
        range: name.syntax().text_range(),
        message: "redundant `test_` prefix in test function name",
    })
}
