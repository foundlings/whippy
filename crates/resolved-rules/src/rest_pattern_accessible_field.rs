//! Explicitly ignore accessible fields left out of record patterns.
use ra_ap_syntax::{AstNode, TextRange, ast};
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
    let Answer::RecordFields(fields) = facts.answer(site.ask().span, whippy_evidence::Want::RecordFields)? else {
        return None;
    };
    let (message, replacement, insert) = match fields {
        RecordFields::Missing(names) if !names.is_empty() => (
            "consider explicitly ignoring remaining fields with wildcard patterns (`x: _`)",
            names.iter().map(|name| format!("{name}: _")).collect::<Vec<_>>().join(", "),
            false,
        ),
        RecordFields::MissingWithRest(names) if !names.is_empty() => (
            "consider explicitly ignoring remaining fields with wildcard patterns (`x: _`)",
            format!("{}, ", names.iter().map(|name| format!("{name}: _")).collect::<Vec<_>>().join(", ")),
            true,
        ),
        _ => return None,
    };
    let edit = if insert {
        crate::SourceEdit { range: TextRange::empty(site.edit.range.start()), replacement }
    } else {
        crate::SourceEdit { range: site.edit.range, replacement }
    };
    Some((Candidate {
        lint: &LINT,
        range: site.range,
        message,
    }, edit))
}

#[cfg(test)]
#[path = "tests/rest_pattern_accessible_field.rs"]
mod tests;
