use crate::too_many_arguments::Signature;
use ra_ap_syntax::TextRange;
use whippy_candidate::Candidate;

static LINT: whippy_levels::Lint<'static> = whippy_levels::Lint {
    name: "unfulfilled_lint_expectations",
    groups: &[],
    default: whippy_levels::Level::Warn,
};

/// Only inspect targets still pending after all nested checks have run.
#[must_use]
pub fn check(name: &str, range: TextRange, signatures: &[Signature]) -> Option<Candidate> {
    (name == crate::too_many_arguments::LINT.name
        && signatures.iter().any(|s| {
            s.attributes
                .is_some_and(|attrs| attrs.contains_range(range))
        }))
    .then_some(Candidate {
        lint: &LINT,
        range,
        message: "this lint expectation is unfulfilled",
    })
}

#[cfg(test)]
#[path = "tests/unfulfilled_lint_expectations.rs"]
mod tests;
