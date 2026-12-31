//! Delimiters shared by the checks on written Markdown.
use crate::documentation::{Document, Line};

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Role<'a> {
    Prose,
    Open(&'a str),
    Close,
    Code,
    Other,
}

/// Written Markdown and the shared block classification for each source line.
pub struct Markup<'a> {
    pub(crate) lines: Vec<Line<'a>>,
    pub(crate) roles: Vec<Role<'a>>,
}

impl<'a> Markup<'a> {
    #[must_use]
    pub fn lower(document: &'a Document) -> Self {
        Self::from_lines(document.lines().collect())
    }

    #[must_use]
    pub fn lower_for_footnotes(document: &'a Document) -> Self {
        Self::from_lines(document.footnote_lines().collect())
    }

    fn from_lines(lines: Vec<Line<'a>>) -> Self {
        let roles = roles(lines.iter().map(|line| line.text)).collect();
        Self { lines, roles }
    }

    pub(crate) fn prose(
        &self,
        observe: impl FnMut(Line<'a>, &str, usize, &[std::ops::Range<usize>]),
    ) {
        prose_lines(&self.lines, &self.roles, observe);
    }
}

pub(crate) fn roles<'a>(lines: impl Iterator<Item = &'a str>) -> impl Iterator<Item = Role<'a>> {
    let mut fence = None;
    let mut html_comment = false;
    lines.map(move |line| {
        let text = line.trim_start_matches(' ');
        let indent = line.len().saturating_sub(text.len());
        // A list marker can precede the opening fence. The closing fence
        // is indented relative to the list item's content.
        let (list_indent, content) = if fence.is_none() {
            list_item(line).unwrap_or((0, text))
        } else {
            (0, text)
        };
        let marker = content
            .as_bytes()
            .first()
            .copied()
            .filter(|m| matches!(m, b'`' | b'~'));
        let run = marker.map_or(0, |marker| {
            content.bytes().take_while(|byte| *byte == marker).count()
        });
        let suffix = content.get(run..).unwrap_or_default().trim();
        if let Some((delimiter, minimum, offset)) = fence {
            if indent.saturating_sub(offset) < 4
                && marker == Some(delimiter)
                && run >= minimum
                && suffix.is_empty()
            {
                fence = None;
                return Role::Close;
            }
            return Role::Code;
        }
        if html_comment || text.starts_with("<!--") {
            html_comment = !text.contains("-->");
            return Role::Other;
        }
        if let Some(marker) = marker
            && indent < 4
            && run >= 3
            && (marker != b'`' || !suffix.contains('`'))
        {
            fence = Some((marker, run, list_indent));
            return Role::Open(suffix);
        }
        if indent >= 4 || text.starts_with('\t') || text.starts_with('<') || text.starts_with('>') {
            return Role::Other;
        }
        Role::Prose
    })
}

pub(crate) fn escaped(text: &str, offset: usize) -> bool {
    text.as_bytes().get(..offset).is_some_and(|prefix| {
        !prefix
            .iter()
            .rev()
            .take_while(|byte| **byte == b'\\')
            .count()
            .is_multiple_of(2)
    })
}

/// Byte ranges occupied by matched backtick runs, including multiline inline code.
pub(crate) fn inline_code(text: &str) -> Vec<std::ops::Range<usize>> {
    let mut delimiters = Vec::new();
    let mut bytes = text.bytes().enumerate().peekable();
    while let Some((start, byte)) = bytes.next() {
        if byte != b'`' {
            continue;
        }
        let mut length = 1usize;
        while bytes.next_if(|(_, byte)| *byte == b'`').is_some() {
            length = length.saturating_add(1);
        }
        delimiters.push((start, length));
    }
    let mut next_by_length = std::collections::HashMap::new();
    let mut matches = vec![None; delimiters.len()];
    for ((start, length), next) in delimiters.iter().rev().zip(matches.iter_mut().rev()) {
        *next = next_by_length.insert(*length, *start);
    }
    let mut ranges = Vec::new();
    for ((start, length), end) in delimiters.into_iter().zip(matches) {
        if ranges
            .last()
            .is_some_and(|range: &std::ops::Range<usize>| range.end > start)
            || escaped(text, start)
        {
            continue;
        }
        if let Some(end) = end {
            ranges.push(start..end.saturating_add(length));
        }
    }
    ranges
}

fn non_prose(text: &str) -> Vec<std::ops::Range<usize>> {
    let inline = inline_code(text);
    let mut spans = Vec::new();
    let last_link_end = text.rfind(')');
    let last_html_end = text.rfind('>');
    let mut consumed = 0;
    for (offset, marker) in text.match_indices([']', '<']) {
        if offset < consumed || escaped(text, offset) || inside_range(offset, &inline) {
            continue;
        }
        let start = offset.saturating_add(1);
        let Some(tail) = text.get(start..) else {
            continue;
        };
        let end = if marker == "]" {
            if last_link_end.is_none_or(|end| end < start) {
                continue;
            }
            let Some(destination) = tail.strip_prefix('(') else {
                continue;
            };
            let Some(close) = destination.find(')') else {
                continue;
            };
            start.saturating_add(close).saturating_add(2)
        } else {
            if last_html_end.is_none_or(|end| end < start)
                || !tail.starts_with(|ch: char| ch.is_ascii_alphabetic())
            {
                continue;
            }
            let Some(close) = tail.find('>') else {
                continue;
            };
            start.saturating_add(close).saturating_add(1)
        };
        consumed = end;
        spans.push(start..end);
    }
    spans.extend(inline);
    spans.sort_unstable_by_key(|range| range.start);
    let mut merged: Vec<std::ops::Range<usize>> = Vec::new();
    for span in spans {
        if let Some(last) = merged.last_mut()
            && span.start <= last.end
        {
            last.end = last.end.max(span.end);
            continue;
        }
        merged.push(span);
    }
    merged
}

fn prose_lines<'a>(
    lines: &[Line<'a>],
    roles: &[Role<'_>],
    mut observe: impl FnMut(Line<'a>, &str, usize, &[std::ops::Range<usize>]),
) {
    let mut group = Vec::new();
    let mut paragraph = String::new();
    for (line, role) in lines
        .iter()
        .zip(roles)
        .chain(lines.first().map(|line| (line, &Role::Other)))
    {
        if *role == Role::Prose && !line.text.trim().is_empty() {
            group.push((*line, paragraph.len()));
            paragraph.push_str(line.text);
            paragraph.push('\n');
        } else if !group.is_empty() {
            let code = non_prose(&paragraph);
            for (line, start) in group.drain(..) {
                observe(line, &paragraph, start, &code);
            }
            paragraph.clear();
        }
    }
}

pub(crate) fn inside_range(offset: usize, code: &[std::ops::Range<usize>]) -> bool {
    code.get(code.partition_point(|range| range.end <= offset))
        .is_some_and(|range| range.contains(&offset))
}

/// A simple atx heading, permitting up to three spaces before its marker.
pub(crate) fn heading(line: &str) -> Option<(usize, &str)> {
    let text = line.trim_start_matches(' ');
    let indent = line.len().checked_sub(text.len())?;
    let marker = text.bytes().take_while(|byte| *byte == b'#').count();
    let tail = text.get(marker..)?;
    if indent > 3 || !(1..=6).contains(&marker) || !tail.starts_with(char::is_whitespace) {
        return None;
    }
    let content = tail.trim_start();
    Some((line.len().checked_sub(content.len())?, content))
}

/// Opening marker of a written unordered or ordered list item.
pub(crate) fn list_item(line: &str) -> Option<(usize, &str)> {
    let text = line.trim_start_matches(' ');
    let indent = line.len().checked_sub(text.len())?;
    if indent > 3 {
        return None;
    }
    let tail = if let Some(tail) = text.strip_prefix(['-', '+', '*']) {
        tail
    } else {
        let digits = text.bytes().take_while(u8::is_ascii_digit).count();
        if !(1..=9).contains(&digits) {
            return None;
        }
        text.get(digits..)?.strip_prefix(['.', ')'])?
    };
    if !tail.starts_with(char::is_whitespace) {
        return None;
    }
    let content = tail.trim_start();
    Some((line.len().checked_sub(content.len())?, content))
}

pub(crate) fn definition(line: &str) -> Option<(&str, &str)> {
    let (label, target) = line.trim_start().strip_prefix('[')?.split_once("]:")?;
    (!label.is_empty() && !label.contains('[')).then_some((label, target.trim_start()))
}
