//! Report written invocations of the standard todo macro.
use crate::{Invocation, standard};
use whippy_candidate::Candidate;
use whippy_evidence::Origin;

pub static LINT: whippy_levels::Lint<'static> = whippy_levels::Lint {
    name: "clippy::todo",
    groups: &["clippy::restriction"],
    default: whippy_levels::Level::Allow,
};

pub const NAMES: [&str; 1] = ["todo"];

#[must_use]
pub fn check(invocation: &Invocation, origin: Origin, path: &str) -> Option<Candidate> {
    standard(origin, path, &NAMES).then_some(Candidate {
        lint: &LINT,
        range: invocation.range,
        message: "`todo` should not be present in production code",
    })
}
