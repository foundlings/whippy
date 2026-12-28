use crate::{Invocation, output_format::Text, standard};
use whippy_candidate::Candidate;
use whippy_evidence::Origin;

pub static LINT: whippy_levels::Lint<'static> = whippy_levels::Lint {
    name: "clippy::write_with_newline",
    groups: &["clippy::all", "clippy::default", "clippy::style"],
    default: whippy_levels::Level::Warn,
};

pub(crate) const NAMES: &[&str] = &["write"];

pub(crate) fn applies(invocation: &Invocation) -> bool {
    invocation.output.as_ref().and_then(|output| output.write) == Some(Text::SingleTrailingNewline)
}

pub(crate) fn check(invocation: &Invocation, origin: Origin, path: &str) -> Option<Candidate> {
    (applies(invocation) && standard(origin, path, NAMES)).then_some(Candidate {
        lint: &LINT,
        range: invocation.range,
        message: "using `write!()` with a format string that ends in a single newline",
    })
}

#[cfg(test)]
#[path = "tests/write_with_newline.rs"]
mod tests;
