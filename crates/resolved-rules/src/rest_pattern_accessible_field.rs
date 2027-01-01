//! Explicitly ignore accessible fields left out of record patterns.
use ra_ap_syntax::TextRange;
use whippy_candidate::Candidate;
use whippy_evidence::{Answer, Facts, RecordFields};

use crate::unnecessary_rest_pattern::Site;

pub static LINT: whippy_levels::Lint<'static> = whippy_levels::Lint {
    name: "clippy::rest_pattern_accessible_field",
    groups: &["clippy::restriction"],
    default: whippy_levels::Level::Allow,
};

/// Check a resolved rest pattern, preserving the declaration order supplied by the worker.
#[must_use]
pub fn check(site: &Site, facts: &Facts) -> Option<(Candidate, crate::SourceEdit)> {
    let Answer::RecordFields(fields) =
        facts.answer(site.ask().span, whippy_evidence::Want::RecordFields)?
    else {
        return None;
    };
    let (names, range) = match fields {
        RecordFields::Missing(names) => (names, site.edit.range),
        RecordFields::MissingWithRest(names) => (names, TextRange::empty(site.edit.range.start())),
        _ => return None,
    };
    if names.is_empty() {
        return None;
    }
    let mut replacement = String::new();
    for name in names {
        if !replacement.is_empty() {
            replacement.push_str(", ");
        }
        replacement.push_str(name);
        replacement.push_str(": _");
    }
    if range.is_empty() {
        replacement.push_str(", ");
    }
    let edit = crate::SourceEdit { range, replacement };
    Some((
        Candidate {
            lint: &LINT,
            range: site.range,
            message: "struct destructuring with rest (`..`)",
        },
        edit,
    ))
}

#[cfg(test)]
#[path = "tests/rest_pattern_accessible_field.rs"]
mod tests;
