//! A doc comment directly attached to a statement has no documentation target.
use ra_ap_syntax::{AstNode, SyntaxNode, ast};
use whippy_candidate::Candidate;
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "unused_doc_comments",
    groups: &["unused"],
    default: Level::Warn,
};

#[must_use]
pub fn check(node: &SyntaxNode) -> Option<Candidate> {
    let comment = ast::DocComment::cast(node.clone())?;
    if comment.kind() != ast::AttrKind::Outer {
        return None;
    }
    let statement = node.ancestors().skip(1).find_map(ast::LetStmt::cast)?;
    let first_comment = statement
        .syntax()
        .descendants()
        .filter_map(ast::DocComment::cast)
        .find(|candidate| candidate.kind() == ast::AttrKind::Outer)?;
    if first_comment.syntax() != node {
        return None;
    }
    Some(Candidate {
        lint: &LINT,
        range: node.text_range(),
        message: "doc comment does not document anything",
    })
}

#[cfg(test)]
#[path = "tests/unused_doc_comments.rs"]
mod tests;
