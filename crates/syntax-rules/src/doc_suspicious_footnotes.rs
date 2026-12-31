use std::collections::HashSet;

use crate::{
    doc_markup::{self, Markup},
    documentation::{Form, LiteralSpelling},
};
use whippy_candidate::Candidate;
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::doc_suspicious_footnotes",
    groups: &["clippy::suspicious", "clippy::all"],
    default: Level::Warn,
};

fn label(tail: &str) -> Option<(&str, &str)> {
    let (id, suffix) = tail.split_once(']')?;
    (!id.is_empty() && id.len() <= 63 && id.bytes().all(|byte| byte.is_ascii_digit()))
        .then_some((id, suffix))
}

pub fn check(markup: &Markup<'_>, candidates: &mut Vec<Candidate>) {
    if !markup.lines.iter().any(|line| line.text.contains("[^")) {
        return;
    }
    let mut definitions = HashSet::new();
    let mut references = Vec::new();
    markup.prose(|line, _, start, code| {
        if matches!(
            line.form,
            Form::Literal {
                spelling: LiteralSpelling::CookedWithEscapes,
                ..
            }
        ) && line.source_map.is_none()
        {
            return;
        }
        for (offset, _) in line.text.match_indices("[^") {
            if line.text.as_bytes().get(offset.saturating_sub(1)) == Some(&b'\\')
                || doc_markup::inside_range(start.saturating_add(offset), code)
            {
                continue;
            }
            let Some((id, suffix)) = line.text.get(offset.saturating_add(2)..).and_then(label)
            else {
                continue;
            };
            if suffix.starts_with(':')
                && line
                    .text
                    .get(..offset)
                    .is_some_and(|prefix| prefix.trim().is_empty())
            {
                definitions.insert(id);
            } else if let Some(range) = line.range(offset, id.len().saturating_add(3)) {
                let range = if matches!(line.form, Form::Literal { .. }) {
                    line.fragment
                } else {
                    range
                };
                references.push((id, range));
            }
        }
    });
    for (reference, range) in references {
        if !definitions.contains(reference) {
            candidates.push(Candidate {
                lint: &LINT,
                range,
                message: "looks like a footnote ref, but has no matching footnote",
            });
        }
    }
}

#[cfg(test)]
#[path = "tests/doc_suspicious_footnotes.rs"]
mod tests;
