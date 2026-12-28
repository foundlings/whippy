use crate::{Invocation, output_format::Text, standard};
use whippy_candidate::Candidate;
use whippy_evidence::Origin;

pub static LINT: whippy_levels::Lint<'static> = whippy_levels::Lint {
    name: "clippy::println_empty_string",
    groups: &["clippy::all", "clippy::default", "clippy::style"],
    default: whippy_levels::Level::Warn,
};

pub(crate) const NAMES: &[&str] = &["println", "eprintln"];

pub(crate) fn applies(invocation: &Invocation) -> bool {
    invocation.output.as_ref().and_then(|output| output.print) == Some(Text::Empty)
}

pub(crate) fn check(invocation: &Invocation, origin: Origin, path: &str) -> Option<Candidate> {
    (applies(invocation) && standard(origin, path, NAMES)).then(|| Candidate {
        lint: &LINT,
        range: invocation.range,
        message: if standard(origin, path, &["eprintln"]) {
            "empty string literal in `eprintln!`"
        } else {
            "empty string literal in `println!`"
        },
    })
}

#[cfg(test)]
#[path = "tests/println_empty_string.rs"]
mod tests;
