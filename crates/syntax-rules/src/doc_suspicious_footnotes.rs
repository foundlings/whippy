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
    (!id.is_empty() && id.bytes().all(|byte| byte.is_ascii_digit())).then_some((id, suffix))
}

pub fn check(markup: &Markup<'_>, candidates: &mut Vec<Candidate>) {
    if !markup.lines.iter().any(|line| line.text.contains("[^")) {
        return;
    }
    // Cooked escapes can change the interpretation of later definitions, and
    // a raw attribute in a raw fragment group has an ambiguous primary span.
    if markup.lines.iter().any(|line| {
        matches!(
            line.form,
            Form::Literal {
                spelling: LiteralSpelling::CookedWithEscapes,
                ..
            }
        )
    }) {
        return;
    }
    let grouped_raw = markup
        .lines
        .iter()
        .filter(|line| {
            matches!(
                line.form,
                Form::Literal {
                    spelling: LiteralSpelling::Raw,
                    ..
                }
            )
        })
        .nth(1)
        .is_some();
    let mut definitions = HashSet::new();
    let mut references = Vec::new();
    markup.prose(|line, _, start, code| {
        for (offset, _) in line.text.match_indices("[^") {
            if doc_markup::escaped(line.text, offset)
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
            } else if !(grouped_raw
                && matches!(
                    line.form,
                    Form::Literal {
                        spelling: LiteralSpelling::Raw,
                        ..
                    }
                ))
                && let Some(range) = line.range(offset, id.len().saturating_add(3))
            {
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
