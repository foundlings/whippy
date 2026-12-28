use whippy_candidate::Candidate;
use whippy_levels::{Level, Lint};

use crate::doc_markup::{self, Markup, Role};
use crate::documentation::{Form, Line};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::doc_paragraphs_missing_punctuation",
    groups: &["clippy::restriction"],
    default: Level::Allow,
};

enum Paragraph<'a> {
    Empty,
    Text(Line<'a>),
    Excluded,
}

pub fn check(markup: &Markup<'_>, candidates: &mut Vec<Candidate>) {
    let mut current = Paragraph::Empty;
    let mut pending = None;
    for (line, role) in markup.lines.iter().copied().zip(&markup.roles) {
        let written = line.text.trim();
        if matches!(role, Role::Open(_)) || doc_markup::list_item(line.text).is_some() {
            // A paragraph can introduce a list or code sample without punctuation.
            current = Paragraph::Excluded;
            pending = None;
        } else if written.is_empty() {
            if let Paragraph::Text(end) = current {
                pending = ending(end);
            }
            current = Paragraph::Empty;
        } else if matches!(role, Role::Code | Role::Close) {
            current = Paragraph::Excluded;
        } else if doc_markup::definition(written).is_some() {
            continue;
        } else if doc_markup::heading(line.text).is_some()
            || written.starts_with('|')
            || setext_underline(written)
            || matches!(line.form, Form::Literal { .. })
            || (*role == Role::Other && !autolink(written))
        {
            candidates.extend(pending.take());
            current = Paragraph::Excluded;
        } else if !matches!(current, Paragraph::Excluded) {
            candidates.extend(pending.take());
            current = Paragraph::Text(line);
        }
    }
    candidates.extend(pending);
    if let Paragraph::Text(end) = current {
        candidates.extend(ending(end));
    }
}

fn setext_underline(text: &str) -> bool {
    text.bytes().all(|byte| byte == b'-') || text.bytes().all(|byte| byte == b'=')
}

fn autolink(text: &str) -> bool {
    let Some((url, _)) = text.strip_prefix('<').and_then(|tail| tail.split_once('>')) else {
        return false;
    };
    !url.contains(char::is_whitespace)
        && (url.contains("://") || url.contains('@') || url.starts_with("mailto:"))
}

fn ending(line: Line<'_>) -> Option<Candidate> {
    let written = line.text.trim_end();
    if written.contains("![")
        || (written.ends_with('>')
            && !written.rsplit_once('<').is_some_and(|(_, tail)| {
                tail.contains("://") || tail.contains('@') || tail.starts_with("mailto:")
            }))
    {
        return None;
    }
    let end = written.trim_end_matches(['*', '_', '~']);
    let without_symbols = end.trim_end_matches(|ch: char| {
        ch.is_whitespace()
            || matches!(u32::from(ch), 0x2600..=0x27BF | 0xFE00..=0xFE0F
                       | 0x1F300..=0x1F64F | 0x1F680..=0x1F6FF
                       | 0x1F900..=0x1F9FF | 0x1FA70..=0x1FAFF)
    });
    let terminal = ['.', '?', '!', '…', ':'];
    if without_symbols.is_empty()
        || without_symbols
            .trim_end_matches([')', '"'])
            .ends_with(terminal)
    {
        return None;
    }
    Some(Candidate {
        lint: &LINT,
        range: line.range(end.len(), 0)?,
        message: "doc paragraphs should end with a terminal punctuation mark",
    })
}

#[cfg(test)]
#[path = "tests/doc_paragraphs_missing_punctuation.rs"]
mod tests;
