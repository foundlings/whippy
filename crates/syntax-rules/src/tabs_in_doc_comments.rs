use ra_ap_syntax::{AstNode, TextRange, TextSize, ast};
use whippy_candidate::Candidate;
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::tabs_in_doc_comments",
    groups: &["clippy::all", "clippy::default", "clippy::style"],
    default: Level::Warn,
};

pub fn check(doc: &ast::DocComment, candidates: &mut Vec<Candidate>) {
    let Some(mut offset) = doc
        .syntax()
        .text_range()
        .start()
        .checked_add(ast::DocComment::PREFIX_LEN)
    else {
        return;
    };
    let mut run = None;
    for ch in doc.text().chars().chain(std::iter::once(' ')) {
        if ch == '\t' {
            run.get_or_insert(offset);
        } else if let Some(start) = run.take() {
            candidates.push(Candidate {
                lint: &LINT,
                range: TextRange::new(start, offset),
                message: "using tabs in doc comments is not recommended",
            });
        }
        let Some(next) = offset.checked_add(TextSize::of(ch)) else {
            break;
        };
        offset = next;
    }
}

#[cfg(test)]
#[path = "tests/tabs_in_doc_comments.rs"]
mod tests;
