use whippy_candidate::Candidate;
use whippy_levels::{Level, Lint};

use crate::{doc_markup, doc_markup::{Markup, Role}};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::doc_nested_refdefs",
    groups: &["clippy::default", "clippy::suspicious"],
    default: Level::Warn,
};

pub fn check(markup: &Markup<'_>, candidates: &mut Vec<Candidate>) {
    for (line, role) in markup.lines.iter().zip(&markup.roles) {
        if matches!(role, Role::Code | Role::Open(_) | Role::Close) {
            continue;
        }
        let text = line.text.trim_start();
        let (in_container, definition_text) = if let Some(quoted) = text.strip_prefix('>') {
            (true, quoted.trim_start())
        } else if let Some((_, content)) = doc_markup::list_item(text) {
            (true, content)
        } else {
            (false, text)
        };
        let Some((_label, _target)) = doc_markup::definition(definition_text) else {
            continue;
        };
        if in_container {
            if let Some(range) = line.range(0, line.text.len()) {
                candidates.push(Candidate {
                    lint: &LINT,
                    range,
                    message: "link reference defined in list item or quote",
                });
            }
        }
    }
}

#[cfg(test)]
#[path = "tests/doc_nested_refdefs.rs"]
mod tests;
