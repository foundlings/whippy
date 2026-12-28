use crate::{Invocation, output_format::Text, standard};
use whippy_candidate::Candidate;
use whippy_evidence::Origin;

pub static LINT: whippy_levels::Lint<'static> = whippy_levels::Lint {
    name: "clippy::writeln_empty_string",
    groups: &["clippy::all", "clippy::default", "clippy::style"],
    default: whippy_levels::Level::Warn,
};

pub(crate) const NAMES: &[&str] = &["writeln"];

pub(crate) fn applies(invocation: &Invocation) -> bool {
    invocation.output.as_ref().and_then(|output| output.write) == Some(Text::Empty)
}

pub(crate) fn check(invocation: &Invocation, origin: Origin, path: &str) -> Option<Candidate> {
    (applies(invocation) && standard(origin, path, NAMES)).then_some(Candidate {
        lint: &LINT,
        range: invocation.range,
        message: "empty string literal in `writeln!`",
    })
}

#[cfg(test)]
#[path = "tests/writeln_empty_string.rs"]
mod tests;
