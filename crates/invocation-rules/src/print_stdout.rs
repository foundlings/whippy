use crate::{Invocation, Target, standard};
use whippy_candidate::Candidate;
use whippy_clippy_config::settings::Settings;
use whippy_evidence::Origin;

pub static LINT: whippy_levels::Lint<'static> = whippy_levels::Lint {
    name: "clippy::print_stdout",
    groups: &["clippy::restriction"],
    default: whippy_levels::Level::Allow,
};

pub const NAMES: [&str; 2] = ["print", "println"];

#[must_use]
pub fn check(
    invocation: &Invocation,
    origin: Origin,
    path: &str,
    settings: &Settings,
    target: Target,
) -> Option<Candidate> {
    if target == Target::BuildScript
        || (matches!(target, Target::Test | Target::Harness) && settings.allow_print_in_tests)
        || !standard(origin, path, &NAMES)
    {
        return None;
    }
    Some(Candidate {
        lint: &LINT,
        range: invocation.range,
        message: if standard(origin, path, &["println"]) {
            "use of `println!`"
        } else {
            "use of `print!`"
        },
    })
}

#[cfg(test)]
#[path = "tests/print_stdout.rs"]
mod tests;
