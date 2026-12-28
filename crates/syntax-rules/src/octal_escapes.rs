//! Rust interprets an octal-looking escape as a null followed by digits.
use ra_ap_syntax::{SyntaxKind, SyntaxToken, TextRange, TextSize};
use whippy_candidate::Candidate;
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::octal_escapes",
    groups: &["clippy::all", "clippy::default", "clippy::suspicious"],
    default: Level::Warn,
};

pub fn check(token: &SyntaxToken, candidates: &mut Vec<Candidate>) {
    let prefix = if token.kind() == SyntaxKind::STRING {
        "\""
    } else if token.kind() == SyntaxKind::BYTE_STRING {
        "b\""
    } else {
        return;
    };
    let Some(content) = token
        .text()
        .strip_prefix(prefix)
        .and_then(|s| s.strip_suffix('"'))
    else {
        return;
    };
    if !content.contains("\\0") {
        return;
    }
    let mut position = TextRange::at(token.text_range().start(), TextSize::of(prefix)).end();
    let mut chars = content
        .chars()
        .map(|character| {
            let range = TextRange::at(position, TextSize::of(character));
            position = range.end();
            (range, character)
        })
        .peekable();
    while let Some((start, character)) = chars.next() {
        if character != '\\' || !matches!(chars.next(), Some((_, '0'))) {
            continue;
        }
        let octal_digit = |&(_, character): &(TextRange, char)| matches!(character, '0'..='7');
        let Some((first, _)) = chars.next_if(octal_digit) else {
            continue;
        };
        let last = chars
            .next_if(octal_digit)
            .map_or(first, |(offset, _)| offset);
        candidates.push(Candidate {
            lint: &LINT,
            range: start.cover(last),
            message: "octal-looking escape in a literal",
        });
    }
}

#[cfg(test)]
#[path = "tests/octal_escapes.rs"]
mod tests;
