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
    signatures
        .iter()
        .any(|s| {
            (name == crate::too_many_arguments::LINT.name
                || (name == "clippy::needless_pass_by_value" && s.plain_async))
                && s.attributes
                    .is_some_and(|attrs| attrs.contains_range(range))
        })
        .then(|| unfulfilled(range))
}

#[must_use]
pub fn parameter(
    name: &str,
    range: TextRange,
    parameters: &[crate::unused_variables::Parameter],
    facts: &whippy_evidence::Facts,
) -> Option<Candidate> {
    (name == crate::unused_variables::LINT.name
        && parameters
            .iter()
            .any(|param| param.proves_read(range, facts)))
    .then(|| unfulfilled(range))
}

fn unfulfilled(range: TextRange) -> Candidate {
    Candidate {
        lint: &LINT,
        range,
        message: "this lint expectation is unfulfilled",
    }
}

#[cfg(test)]
#[path = "tests/unfulfilled_lint_expectations.rs"]
mod tests;
