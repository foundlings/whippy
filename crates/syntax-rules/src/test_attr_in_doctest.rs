use ra_ap_syntax::{AstNode, Edition, SourceFile, SyntaxKind, TextRange};
use whippy_candidate::Candidate;
use whippy_levels::{Level, Lint};

use crate::doc_markup::{Markup, Role};
use crate::documentation::Line;

pub static LINT: Lint<'static> = Lint {
    name: "clippy::test_attr_in_doctest",
    groups: &["clippy::suspicious", "clippy::all"],
    default: Level::Warn,
};

fn runs_as_rust(info: &str) -> bool {
    let tags = || info.split(|ch: char| ch == ',' || ch.is_whitespace());
    !tags().any(|tag| matches!(tag, "ignore" | "compile_fail" | "no_run" | "test_harness"))
        && (tags().any(|tag| tag == "rust")
            || tags().all(|tag| {
                matches!(tag, "" | "should_panic" | "standalone_crate")
                    || tag.starts_with("edition")
                    || tag.starts_with("ignore-")
            }))
}

pub fn check(markup: &Markup<'_>, candidates: &mut Vec<Candidate>) {
    let mut opening = None;
    for (index, role) in markup
        .roles
        .iter()
        .copied()
        .chain(std::iter::once(Role::Close))
        .enumerate()
    {
        match role {
            Role::Open(info) if runs_as_rust(info) => opening = Some(index.saturating_add(1)),
            Role::Close => {
                if let Some(start) = opening.take()
                    && let Some(example) = markup.lines.get(start..index)
                {
                    candidates.extend(check_example(example));
                }
            },
            Role::Open(_) | Role::Prose | Role::Code | Role::Other => {},
        }
    }
}

fn check_example(lines: &[Line<'_>]) -> Option<Candidate> {
    if !lines.iter().any(|line| line.text.contains("#[test]")) {
        return None;
    }
    let mut input = String::new();
    for line in lines {
        input.push_str(line.text);
        input.push('\n');
    }
    let parsed = SourceFile::parse(&input, Edition::CURRENT);
    let tree = parsed.tree();
    let mut tokens = tree
        .syntax()
        .descendants_with_tokens()
        .filter_map(ra_ap_syntax::NodeOrToken::into_token)
        .filter(|token| token.kind() != SyntaxKind::WHITESPACE);

    while let Some(token) = tokens.next() {
        if token.text() == "#"
            && tokens.next().is_some_and(|next| next.text() == "[")
            && tokens.next().is_some_and(|next| next.text() == "test")
            && let Some(close) = tokens.next().filter(|next| next.text() == "]")
        {
            let range = TextRange::new(token.text_range().start(), close.text_range().end());
            let mut offset = usize::from(range.start());
            for line in lines {
                if offset < line.text.len() {
                    return Some(Candidate {
                        lint: &LINT,
                        range: line.range(offset, usize::from(range.len()))?,
                        message: "unit tests in doctest are not executed",
                    });
                }
                offset = offset.checked_sub(line.text.len().saturating_add(1))?;
            }
        }
    }
    None
}

#[cfg(test)]
#[path = "tests/test_attr_in_doctest.rs"]
mod tests;
