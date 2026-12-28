use crate::restricted_visibility::{Form, RestrictedVisibility, Scope};
use whippy_candidate::Candidate;
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::needless_pub_self",
    groups: &["clippy::style", "clippy::all"],
    default: Level::Warn,
};

#[must_use]
pub fn check(visibility: &RestrictedVisibility) -> Option<Candidate> {
    if !matches!(visibility.scope, Scope::Current) {
        return None;
    }
    Some(Candidate {
        lint: &LINT,
        range: visibility.range,
        message: match visibility.form {
            Form::Shorthand => "unnecessary `pub(self)`",
            Form::Explicit => "unnecessary `pub(in self)`",
        },
    })
}

#[cfg(test)]
#[path = "tests/needless_pub_self.rs"]
mod tests;
