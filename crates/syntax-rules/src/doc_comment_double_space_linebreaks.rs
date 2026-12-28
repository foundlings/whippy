use crate::{
    doc_markup::{self, Markup},
    documentation::Form,
};
use whippy_candidate::Candidate;
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::doc_comment_double_space_linebreaks",
    groups: &["clippy::pedantic"],
    default: Level::Allow,
};

fn block_start(text: &str) -> bool {
    let text = text.trim_start();
    text.is_empty()
        || text.starts_with(['#', '|'])
        || text.starts_with("---")
        || text.starts_with("***")
        || text.starts_with("___")
        || text.starts_with("- ")
        || text.starts_with("+ ")
        || text.starts_with("* ")
        || text.starts_with("[^") && text.contains("]:")
}

#[must_use]
pub fn check(markup: &Markup<'_>) -> Option<Candidate> {
    if !markup.lines.iter().any(|line| line.text.ends_with("  ")) {
        return None;
    }
    let mut first = None;
    markup.prose(|line, paragraph, start, code| {
        if first.is_some()
            || matches!(line.form, Form::Literal { .. })
            || !line.text.ends_with("  ")
            || line.text.trim().is_empty()
            || line.text.contains('|')
        {
            return;
        }
        let end = line.text.trim_end_matches(' ').len();
        let subsequent = paragraph
            .get(start.saturating_add(line.text.len()).saturating_add(1)..)
            .unwrap_or_default();
        if subsequent.lines().next().is_none_or(block_start)
            || doc_markup::inside_range(start.saturating_add(end), code)
            || line.text.rfind("](").is_some_and(|open| {
                line.text
                    .get(open.saturating_add(2)..)
                    .is_some_and(|tail| !tail.contains(')'))
            })
        {
            return;
        }
        first = line.range(end, 2).map(|range| Candidate {
            lint: &LINT,
            range,
            message: "doc comment uses two spaces for a hard line break",
        });
    });
    first
}

#[cfg(test)]
#[path = "tests/doc_comment_double_space_linebreaks.rs"]
mod tests;
