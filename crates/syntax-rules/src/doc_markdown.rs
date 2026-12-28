use std::{collections::HashMap, ops::Range};

use ra_ap_syntax::TextRange;
use whippy_candidate::Candidate;
use whippy_levels::{Level, Lint};

use crate::doc_markup::{self, Markup, Role};
use crate::documentation::Line;

pub static LINT: Lint<'static> = Lint {
    name: "clippy::doc_markdown",
    groups: &["clippy::pedantic"],
    default: Level::Allow,
};

// Default identifier spellings in Clippy's clippy_config/src/conf.rs.
#[rustfmt::skip]
const ALLOWED: &[&str] = &[
    "AccessKit", "BibLaTeX", "BibTeX", "CamelCase", "ClojureScript", "CoAP", "CoffeeScript",
    "CoreFoundation", "CoreGraphics", "CoreText", "DevOps", "Direct2D", "Direct3D", "DirectWrite",
    "DirectX", "ECMAScript", "EiB", "FreeBSD", "GHz", "GPLv2", "GPLv3",
    "GiB", "GitHub", "GitLab", "GraphQL", "IPv4", "IPv6", "InfiniBand",
    "JavaScript", "KiB", "LaTeX", "MHz", "MariaDB", "MiB", "MinGW",
    "MongoDB", "MySQL", "NaN", "NaNs", "NetBSD", "NixOS", "OAuth",
    "OCaml", "OpenAL", "OpenBSD", "OpenDNS", "OpenExr", "OpenGL", "OpenMP",
    "OpenSSH", "OpenSSL", "OpenStreetMap", "OpenTelemetry", "OpenType", "PiB", "PostScript",
    "PostgreSQL", "PowerPC", "PowerShell", "PureScript", "RoCE", "SQLite", "THz",
    "TeX", "TensorFlow", "TiB", "TrueType", "TypeScript", "WebAssembly", "WebAuthn",
    "WebGL", "WebGL2", "WebGPU", "WebP", "WebRTC", "WebSocket", "WebTransport",
    "YCbCr", "iOS", "macOS", "sRGB",
];

pub fn check(markup: &Markup<'_>, candidates: &mut Vec<Candidate>) {
    let definitions: HashMap<_, _> = markup
        .lines
        .iter()
        .zip(&markup.roles)
        .filter(|&(_, role)| *role == Role::Prose)
        .filter_map(|(line, _)| doc_markup::definition(line.text))
        .map(|(label, destination)| (label.to_ascii_lowercase(), web_url(destination)))
        .collect();

    let mut paragraph = String::new();
    let mut lines = Vec::new();
    for (line, role) in markup.lines.iter().zip(&markup.roles) {
        let trimmed = line.text.trim_start();
        let heading = doc_markup::heading(line.text);
        let item = doc_markup::list_item(line.text);
        let is_quote = trimmed.starts_with('>');
        let is_prose = (*role == Role::Prose || is_quote || inline_html_line(trimmed))
            && !matches!(role, Role::Code | Role::Open(_) | Role::Close)
            && !trimmed.is_empty()
            && doc_markup::definition(line.text).is_none();
        if !is_prose
            || heading.is_some()
            || item.is_some()
            || lines
                .last()
                .is_some_and(|line: &ParagraphLine<'_>| line.quoted != is_quote)
        {
            flush(&mut paragraph, &mut lines, &definitions, candidates);
        }
        if !is_prose {
            continue;
        }
        let quote_text = trimmed.trim_start_matches('>').trim_start();
        let (offset, text) = heading.or(item).unwrap_or_else(|| {
            if is_quote {
                (line.text.len().saturating_sub(quote_text.len()), quote_text)
            } else {
                (0, line.text)
            }
        });
        lines.push(ParagraphLine {
            line: *line,
            offset,
            range: paragraph.len()..paragraph.len().saturating_add(text.len()),
            quoted: is_quote,
        });
        paragraph.push_str(text);
        paragraph.push('\n');
        if heading.is_some() {
            flush(&mut paragraph, &mut lines, &definitions, candidates);
        }
    }
    flush(&mut paragraph, &mut lines, &definitions, candidates);
}

fn inline_html_line(text: &str) -> bool {
    text.starts_with("<code")
        || text.starts_with("<q>")
        || text.starts_with("</code>")
        || text.starts_with("</q>")
        || text.starts_with('<') && text.contains("://")
}

struct ParagraphLine<'a> {
    line: Line<'a>,
    offset: usize,
    range: Range<usize>,
    quoted: bool,
}

fn flush(
    text: &mut String,
    lines: &mut Vec<ParagraphLine<'_>>,
    definitions: &HashMap<String, bool>,
    candidates: &mut Vec<Candidate>,
) {
    if lines.is_empty() {
        return;
    }
    let code = doc_markup::inline_code(text);
    let markup = exclusions(text, &code, definitions);
    let unbalanced = text.match_indices('`').any(|(offset, _)| {
        !doc_markup::escaped(text, offset)
            && !doc_markup::inside_range(offset, &code)
            && !doc_markup::inside_range(offset, &markup)
    });
    if unbalanced {
        if let Some(range) = paragraph_span(text, lines, &code) {
            candidates.push(Candidate {
                lint: &LINT,
                range,
                message: "backticks are unbalanced",
            });
        }
    } else {
        let mut masks: Vec<_> = code.iter().chain(&markup).collect();
        masks.sort_unstable_by_key(|span| span.start);
        let mut first = 0;
        for line in lines.iter() {
            while masks
                .get(first)
                .is_some_and(|span| span.end <= line.range.start)
            {
                first = first.saturating_add(1);
            }
            let mut start = line.range.start;
            for span in masks
                .iter()
                .skip(first)
                .take_while(|span| span.start < line.range.end)
            {
                scan_segment(
                    text,
                    line,
                    start..span.start.min(line.range.end),
                    candidates,
                );
                start = start.max(span.end);
            }
            scan_segment(text, line, start..line.range.end, candidates);
        }
    }
    lines.clear();
    text.clear();
}

fn paragraph_span(
    text: &str,
    lines: &[ParagraphLine<'_>],
    code: &[Range<usize>],
) -> Option<TextRange> {
    let first = lines.first()?;
    let last = lines.last()?;
    let starts_at_fragment = code.iter().any(|span| {
        text.get(span.clone())
            .is_some_and(|code| code.contains('\n'))
    });
    let start = if starts_at_fragment {
        first.line.fragment.start()
    } else {
        let indent = first
            .line
            .text
            .len()
            .saturating_sub(first.line.text.trim_start().len());
        first.line.range(indent, 0)?.start()
    };
    let end = last
        .line
        .range(last.offset.saturating_add(last.range.len()), 0)?
        .end();
    Some(TextRange::new(start, end))
}

fn exclusions(
    text: &str,
    code: &[Range<usize>],
    definitions: &HashMap<String, bool>,
) -> Vec<Range<usize>> {
    let mut spans = Vec::new();
    let mut consumed = 0;
    for (offset, marker) in text.match_indices(['<', '[']) {
        if offset < consumed
            || doc_markup::inside_range(offset, code)
            || doc_markup::escaped(text, offset)
        {
            continue;
        }
        let Some(tail) = text.get(offset.saturating_add(1)..) else {
            continue;
        };
        if marker == "<" {
            if let Some(end) = html_end(tail) {
                consumed = offset.saturating_add(end).saturating_add(1);
                spans.push(offset..consumed);
            }
            continue;
        }
        let Some((label, suffix)) = tail.split_once(']') else {
            continue;
        };
        if label.contains('[') {
            continue;
        }
        let end = offset.saturating_add(label.len()).saturating_add(2);
        let image = text
            .get(..offset)
            .is_some_and(|prefix| prefix.ends_with('!'));
        let exclusion =
            if let Some((dest, _)) = suffix.strip_prefix('(').and_then(|s| s.split_once(')')) {
                Some((web_url(dest), dest.len().saturating_add(2)))
            } else if let Some((reference, _)) =
                suffix.strip_prefix('[').and_then(|s| s.split_once(']'))
            {
                let target = if reference.is_empty() {
                    label
                } else {
                    reference
                };
                Some((
                    definitions
                        .get(&target.to_ascii_lowercase())
                        .copied()
                        .unwrap_or(false),
                    reference.len().saturating_add(2),
                ))
            } else {
                definitions
                    .get(&label.to_ascii_lowercase())
                    .map(|external| (*external, 0))
            };
        if let Some((external, length)) = exclusion {
            consumed = end.saturating_add(length);
            spans.push(if external || image {
                offset..consumed
            } else {
                end..consumed
            });
        }
    }
    spans
}

fn html_end(tail: &str) -> Option<usize> {
    let open = tail.find('>')?;
    let tag = tail.get(..open)?;
    if !tag.starts_with(|ch: char| ch.is_ascii_alphabetic() || ch == '/') {
        return None;
    }
    let name = tag.split_whitespace().next()?;
    if matches!(name, "code" | "q" | "blockquote") {
        let mut rest = tail.get(open.saturating_add(1)..)?;
        let close = match name {
            "code" => "</code>",
            "q" => "</q>",
            _ => "</blockquote>",
        };
        rest = rest.split_once(close)?.1;
        return tail.len().checked_sub(rest.len());
    }
    Some(open.saturating_add(1))
}

fn scan_segment(
    paragraph: &str,
    line: &ParagraphLine<'_>,
    segment: Range<usize>,
    candidates: &mut Vec<Candidate>,
) {
    let segment_start = segment.start;
    let Some(text) = paragraph.get(segment) else {
        return;
    };
    for raw in text.split(|ch: char| ch.is_whitespace() || ch == '\'') {
        let word = word(raw);
        let message = if web_url(word) {
            "you should put bare URLs between `<`/`>` or make a proper Markdown link"
        } else if !line.quoted && needs_backticks(word) {
            "item in documentation is missing backticks"
        } else {
            continue;
        };
        let local = word.as_ptr().addr().saturating_sub(text.as_ptr().addr());
        let offset = line.offset.saturating_add(
            segment_start
                .saturating_sub(line.range.start)
                .saturating_add(local),
        );
        if let Some(range) = line.line.range(offset, word.len()) {
            candidates.push(Candidate {
                lint: &LINT,
                range,
                message,
            });
        }
    }
}

fn word(raw: &str) -> &str {
    let trim = |ch: char| !ch.is_alphanumeric() && ch != ':';
    let mut word = raw.trim_matches(trim);
    if !word.starts_with("::") {
        word = word.trim_start_matches(':');
    }
    let start = word.as_ptr().addr().saturating_sub(raw.as_ptr().addr());
    let end = start.saturating_add(word.len());
    let tail = raw.get(end..).unwrap_or_default();
    let parens = word
        .bytes()
        .filter(|byte| *byte == b'(')
        .count()
        .saturating_sub(word.bytes().filter(|byte| *byte == b')').count());
    let extra = if tail.starts_with("()") {
        2
    } else {
        tail.bytes()
            .take(parens)
            .take_while(|byte| *byte == b')')
            .count()
    };
    word = raw.get(start..end.saturating_add(extra)).unwrap_or(word);
    if word.ends_with(':') && !word.ends_with("::") {
        word = word.trim_end_matches(':');
    }
    word
}

fn needs_backticks(word: &str) -> bool {
    if word.chars().all(|ch| ch == ':') || word.contains("\\_") {
        return false;
    }
    let has_underscore = word.contains('_');
    if has_underscore && word.contains('-') {
        return false;
    }
    (has_underscore || word.contains("::") || word.ends_with("()") || upper_camel_case(word))
        && ALLOWED.binary_search(&word).is_err()
}

fn upper_camel_case(word: &str) -> bool {
    if word.starts_with(|ch: char| ch.is_ascii_lowercase() || ch.is_ascii_digit()) {
        return false;
    }
    let mut stem = word.strip_suffix('s').unwrap_or(word);
    if let Some(acronym) = word
        .strip_suffix("es")
        .filter(|prefix| {
            prefix.ends_with(['X', 'S']) && prefix.bytes().all(|byte| byte.is_ascii_uppercase())
        })
        .or_else(|| {
            word.strip_suffix("ified")
                .filter(|prefix| prefix.bytes().all(|byte| byte.is_ascii_uppercase()))
        })
    {
        stem = acronym;
    }
    stem.chars().all(char::is_alphanumeric)
        && stem.chars().filter(|ch| ch.is_uppercase()).take(2).count() == 2
        && stem.chars().any(char::is_lowercase)
}

fn web_url(word: &str) -> bool {
    let Some((scheme, rest)) = word.split_once("://") else {
        return false;
    };
    matches!(scheme, "http" | "https" | "ftp" | "file")
        && !rest.is_empty()
        && !rest.starts_with(':')
        && !rest.contains(['<', '>', '[', ']', '"', '`'])
}

#[cfg(test)]
#[path = "tests/doc_markdown.rs"]
mod tests;
