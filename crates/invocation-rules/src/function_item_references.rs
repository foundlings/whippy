//! Function item references used with pointer formatting in standard output macros.
use ra_ap_syntax::TextRange;
use whippy_evidence::Ask;
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "function_item_references",
    groups: &[],
    default: Level::Warn,
};

pub(crate) fn check(range: TextRange, evidence: Ask) -> super::format_calls::Check {
    super::format_calls::Check {
        lint: &LINT,
        message: "taking a reference to a function item does not give a function pointer",
        range,
        evidence: Some(evidence),
    }
}

#[cfg(test)]
#[path = "tests/function_item_references.rs"]
mod tests;
