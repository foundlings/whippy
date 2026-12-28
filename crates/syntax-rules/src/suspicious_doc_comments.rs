use ra_ap_syntax::{AstNode, TextRange, ast};
use whippy_candidate::Candidate;
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::suspicious_doc_comments",
    groups: &["clippy::all", "clippy::default", "clippy::suspicious"],
    default: Level::Warn,
};

#[must_use]
pub fn check(owner: &ra_ap_syntax::SyntaxNode) -> Option<Candidate> {
    let mut misplaced = owner
        .children()
        .filter_map(ast::DocComment::cast)
        .filter(|doc| doc.kind() == ast::AttrKind::Outer && doc.text().starts_with('!'));
    let first = misplaced.next()?;
    let end = misplaced
        .last()
        .map_or(first.syntax().text_range(), |last| {
            last.syntax().text_range()
        })
        .end();
    Some(Candidate {
        lint: &LINT,
        range: TextRange::new(first.syntax().text_range().start(), end),
        message: "this is an outer doc comment and does not apply to the parent module or crate",
    })
}

#[cfg(test)]
#[path = "tests/suspicious_doc_comments.rs"]
mod tests;
