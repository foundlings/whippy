//! Detect pointer formatting in written standard formatting macros.
use whippy_evidence::{FormatCapture, FormattingTrait};
use whippy_levels::{Level, Lint};

use crate::format_calls::{Check, Format};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::pointer_format",
    groups: &["clippy::restriction"],
    default: Level::Allow,
};

pub(crate) fn collect(format: &Format<'_>, checks: &mut Vec<Check>) {
    for placeholder in &format.template.placeholders {
        if placeholder.pointer {
            if let Some(range) = format.source(placeholder.range) {
                checks.push(Check {
                    lint: &LINT,
                    message: "pointer formatting detected",
                    range,
                    evidence: None,
                });
            }
        }
        if placeholder.formatting != Some(FormattingTrait::Debug) {
            continue;
        }
        let Some(ask) = format.type_of(&placeholder.value, FormatCapture::PointerDebug) else {
            continue;
        };
        let range = format.source(placeholder.range);
        if let Some(range) = range {
            checks.push(Check {
                lint: &LINT,
                message: "pointer formatting detected",
                range,
                evidence: Some(ask),
            });
        }
    }
}

#[cfg(test)]
#[path = "tests/pointer_format.rs"]
mod tests;
