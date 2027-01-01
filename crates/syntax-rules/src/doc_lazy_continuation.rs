use whippy_candidate::Candidate;
use whippy_levels::{Level, Lint};

use ra_ap_syntax::TextRange;
use crate::{doc_markup, doc_markup::{Markup, Role}};

/// Source-mapped insertion for a diagnosed list continuation.
pub struct IndentationEdit {
    /// Primary diagnostic range associated with the insertion.
    pub candidate: TextRange,
    /// Zero-width source range before the continuation text.
    pub insertion: TextRange,
    /// Spaces needed to align this continuation with its list item.
    pub replacement: String,
}

pub static LINT: Lint<'static> = Lint {
    name: "clippy::doc_lazy_continuation",
    groups: &["clippy::default", "clippy::style"],
    default: Level::Warn,
};

pub fn check(
    markup: &Markup<'_>,
    candidates: &mut Vec<Candidate>,
) -> Vec<IndentationEdit> {
    let mut continuation = 0usize;
    let mut edits = Vec::new();
    for (line, role) in markup.lines.iter().zip(&markup.roles) {
        if matches!(role, Role::Code | Role::Open(_) | Role::Close) {
            continuation = 0;
            continue;
        }
        if line.text.trim().is_empty() {
            continuation = 0;
            continue;
        }
        if let Some((_, content)) = doc_markup::list_item(line.text) {
            continuation = content
                .as_ptr()
                .addr()
                .saturating_sub(line.text.as_ptr().addr());
            continue;
        }
        let leading = line.text.bytes().take_while(|byte| *byte == b' ').count();
        if continuation != 0
            && leading < continuation
            && !line.text.trim_start().starts_with(['>', '#'])
        {
            if let Some(range) = line.range(0, line.text.len())
                && let Some(insertion) = line.range(leading, 0)
            {
                edits.push(IndentationEdit {
                    candidate: range,
                    insertion,
                    replacement: " ".repeat(continuation - leading),
                });
                candidates.push(Candidate {
                    lint: &LINT,
                    range,
                    message: "doc list item without indentation",
                });
            }
        }
    }
    edits
}

#[cfg(test)]
#[path = "tests/doc_lazy_continuation.rs"]
mod tests;
