use crate::format_calls::{Check, Format};

pub static LINT: whippy_levels::Lint<'static> = whippy_levels::Lint {
    name: "clippy::uninlined_format_args",
    groups: &["clippy::pedantic"],
    default: whippy_levels::Level::Allow,
};

pub(crate) fn check(format: &Format<'_>) -> Option<Check> {
    format.has_inlineable_argument().then_some(Check {
        lint: &LINT,
        message: "variables can be used directly in the formatting string",
        range: format.range,
        evidence: None,
    })
}

#[cfg(test)]
#[path = "tests/uninlined_format_args.rs"]
mod tests;
