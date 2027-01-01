use ra_ap_syntax::{AstNode, SyntaxNode, ast};
use whippy_candidate::Candidate;
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::question_mark_used",
    groups: &["clippy::restriction"],
    default: Level::Allow,
};

#[must_use]
pub fn check(node: &SyntaxNode) -> Option<Candidate> {
    let expression = ast::TryExpr::cast(node.clone())?;
    Some(Candidate {
        lint: &LINT,
        range: expression.syntax().text_range(),
        message: "the `?` operator was used",
    })
}

#[cfg(test)]
#[path = "tests/question_mark_used.rs"]
mod tests;
