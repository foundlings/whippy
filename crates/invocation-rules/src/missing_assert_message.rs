//! Report standard assertions without a custom panic message.
use crate::{Invocation, Target, standard};
use whippy_candidate::Candidate;
use whippy_evidence::Origin;

pub static LINT: whippy_levels::Lint<'static> = whippy_levels::Lint {
    name: "clippy::missing_assert_message",
    groups: &["clippy::restriction"],
    default: whippy_levels::Level::Allow,
};

pub const NAMES: [&str; 6] = [
    "assert",
    "assert_eq",
    "assert_ne",
    "debug_assert",
    "debug_assert_eq",
    "debug_assert_ne",
];

#[must_use]
pub fn check(
    invocation: &Invocation,
    origin: Origin,
    path: &str,
    target: Target,
) -> Option<Candidate> {
    let Some(name) = path.rsplit("::").next() else {
        return None;
    };
    let expected_arity = match name {
        "assert" | "debug_assert" => 1,
        "assert_eq" | "assert_ne" | "debug_assert_eq" | "debug_assert_ne" => 2,
        _ => return None,
    };
    if target == Target::Test
        || !standard(origin, path, &NAMES)
        || invocation.assertion_arity? != expected_arity
    {
        return None;
    }
    Some(Candidate {
        lint: &LINT,
        range: invocation.range,
        message: "assert without any message",
    })
}

#[cfg(test)]
#[path = "tests/missing_assert_message.rs"]
mod tests;
