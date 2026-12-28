use crate::doc_markup::{self, Markup};
use whippy_candidate::Candidate;
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::doc_link_with_quotes",
    groups: &["clippy::pedantic"],
    default: Level::Allow,
};

pub fn check(markup: &Markup<'_>, candidates: &mut Vec<Candidate>) {
    if !markup
        .lines
        .iter()
        .any(|line| line.text.contains(['\'', '"']))
    {
        return;
    }
    markup.prose(|line, _, start, code| {
        let mut consumed = 0;
        for (open, tail) in line
            .text
            .match_indices('[')
            .filter_map(|(open, _)| Some((open, line.text.get(open.saturating_add(1)..)?)))
        {
            if open < consumed
                || doc_markup::escaped(line.text, open)
                || doc_markup::inside_range(start.saturating_add(open), code)
                || line
                    .text
                    .get(..open)
                    .is_some_and(|prefix| prefix.ends_with('!'))
            {
                continue;
            }
            let Some(quote) = tail
                .chars()
                .next()
                .filter(|quote| matches!(quote, '\'' | '"'))
            else {
                continue;
            };
            let Some((label, suffix)) = tail.split_once(']') else {
                continue;
            };
            if label.len() < 3
                || !label.ends_with(quote)
                || label.contains('[')
                || doc_markup::escaped(tail, label.len().saturating_sub(1))
            {
                continue;
            }
            consumed = open.saturating_add(label.len()).saturating_add(2);
            if suffix.starts_with('[')
                && let Some(end) = suffix.find(']')
            {
                consumed = consumed.saturating_add(end).saturating_add(1);
            }
            if let Some(range) = line.range(open.saturating_add(1), label.len()) {
                candidates.push(Candidate {
                    lint: &LINT,
                    range,
                    message: "possible intra-doc link using quotes instead of backticks",
                });
            }
        }
    });
}

#[cfg(test)]
#[path = "tests/doc_link_with_quotes.rs"]
mod tests;
