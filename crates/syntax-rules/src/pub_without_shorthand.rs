use crate::restricted_visibility::{Form, RestrictedVisibility};
use whippy_candidate::Candidate;
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::pub_without_shorthand",
    groups: &["clippy::restriction"],
    default: Level::Allow,
};

#[must_use]
pub fn check(visibility: &RestrictedVisibility) -> Option<Candidate> {
    matches!(visibility.form, Form::Explicit).then_some(Candidate {
        lint: &LINT,
        range: visibility.range,
        message: "usage of `pub` with `in`",
    })
}

#[cfg(test)]
#[path = "tests/pub_without_shorthand.rs"]
mod tests;
