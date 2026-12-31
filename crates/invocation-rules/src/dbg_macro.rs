use crate::{Invocation, Target, standard};
use whippy_candidate::Candidate;
use whippy_clippy_config::settings::Settings;
use whippy_evidence::Origin;

pub static LINT: whippy_levels::Lint<'static> = whippy_levels::Lint {
    name: "clippy::dbg_macro",
    groups: &["clippy::restriction"],
    default: whippy_levels::Level::Allow,
};

pub const NAMES: [&str; 1] = ["dbg"];

#[must_use]
pub fn check(
    invocation: &Invocation,
    origin: Origin,
    path: &str,
    settings: &Settings,
    target: Target,
) -> Option<Candidate> {
    if (target == Target::Test && settings.allow_dbg_in_tests)
        || !standard(origin, path, &NAMES)
    {
        return None;
    }
    Some(Candidate {
        lint: &LINT,
        range: invocation.range,
        message: "the `dbg!` macro is intended as a debugging tool",
    })
}

#[cfg(test)]
#[path = "tests/dbg_macro.rs"]
mod tests;
