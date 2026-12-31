use whippy_candidate::Candidate;
use whippy_levels::{Level, Lint};

use crate::{
    doc_markup::{self, Markup, Role},
    documentation::Form,
};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::doc_broken_link",
    groups: &["clippy::pedantic"],
    default: Level::Allow,
};

pub fn check(markup: &Markup<'_>, source: &str, candidates: &mut Vec<Candidate>) {
    for ((line, next), (role, next_role)) in markup
        .lines
        .iter()
        .zip(markup.lines.iter().skip(1))
        .zip(markup.roles.iter().zip(markup.roles.iter().skip(1)))
    {
        if *role != Role::Prose
            || *next_role != Role::Prose
            || line.form != Form::Line
            || next.form != Form::Line
            || !adjacent_fragments(source, line.fragment, next.fragment)
            || next.text.trim_start().starts_with(')')
        {
            continue;
        }
        broken_links(line.text, |start| {
            if doc_markup::escaped(line.text, start) {
                return;
            }
            if let Some(range) = line.range(start, line.text.len().saturating_sub(start)) {
                candidates.push(Candidate {
                    lint: &LINT,
                    range,
                    message: "possible broken doc link: broken across multiple lines",
                });
            }
        });
    }
}

fn adjacent_fragments(
    source: &str,
    previous: ra_ap_syntax::TextRange,
    next: ra_ap_syntax::TextRange,
) -> bool {
    let Some(gap) = source.get(usize::from(previous.end())..usize::from(next.start())) else {
        return false;
    };
    let Some(indentation) = gap.strip_prefix("\r\n").or_else(|| gap.strip_prefix('\n')) else {
        return false;
    };
    indentation.bytes().all(|byte| matches!(byte, b' ' | b'\t'))
}

fn broken_links(line: &str, mut report: impl FnMut(usize)) {
    for (close, _) in line.match_indices("](") {
        let Some(open) = line.get(..close).and_then(|prefix| prefix.rfind('[')) else {
            continue;
        };
        if doc_markup::escaped(line, open) {
            continue;
        }
        let url_start = close.saturating_add(2);
        let Some(url) = line.get(url_start..) else {
            continue;
        };
        let destination = url
            .split_once("](")
            .map_or(url, |(before_next, _)| before_next);
        if !(destination.starts_with("http://") || destination.starts_with("https://"))
            || destination.contains(')')
        {
            continue;
        }
        report(open);
    }
}

#[cfg(test)]
#[path = "tests/doc_broken_link.rs"]
mod tests;
