//! Report written invocations of the standard unreachable macro.
use crate::{Invocation, standard};
use whippy_candidate::Candidate;
use whippy_evidence::Origin;

pub static LINT: whippy_levels::Lint<'static> = whippy_levels::Lint {
    name: "clippy::unreachable",
    groups: &["clippy::restriction"],
    default: whippy_levels::Level::Allow,
};

pub const NAMES: [&str; 1] = ["unreachable"];

#[must_use]
pub fn check(invocation: &Invocation, origin: Origin, path: &str) -> Option<Candidate> {
    standard(origin, path, &NAMES).then_some(Candidate {
        lint: &LINT,
        range: invocation.range,
        message: "usage of the `unreachable!` macro",
    })
}

#[cfg(test)]
#[path = "tests/unreachable.rs"]
mod tests;
