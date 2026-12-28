use whippy_candidate::Candidate;
use whippy_evidence::Origin;

use crate::{Invocation, standard};

pub static LINT: whippy_levels::Lint<'static> = whippy_levels::Lint {
    name: "clippy::write_literal",
    groups: &["clippy::all", "clippy::default", "clippy::style"],
    default: whippy_levels::Level::Warn,
};

pub(crate) const NAMES: &[&str] = &["write", "writeln"];

pub(crate) fn applies(invocation: &Invocation) -> bool {
    invocation
        .output
        .as_ref()
        .is_some_and(|output| output.write_literals.is_some())
}

pub(crate) fn check(invocation: &Invocation, origin: Origin, path: &str) -> Option<Candidate> {
    let range = invocation.output.as_ref()?.write_literals?;
    standard(origin, path, NAMES).then_some(Candidate {
        lint: &LINT,
        range,
        message: "literal with an empty format string",
    })
}

#[cfg(test)]
#[path = "tests/write_literal.rs"]
mod tests;
