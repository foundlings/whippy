//! Parentheses around direct control-flow and return expressions are unnecessary.
use ra_ap_syntax::{AstNode, SyntaxNode, ast};
use whippy_candidate::Candidate;
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "unused_parens",
    groups: &["unused"],
    default: Level::Warn,
};

#[must_use]
pub fn check(node: &SyntaxNode) -> Option<Candidate> {
    let parens = ast::ParenExpr::cast(node.clone())?;
    let owner = node.parent()?;
    let direct = ast::IfExpr::cast(owner.clone()).is_some_and(|item| {
        item.condition()
            .is_some_and(|condition| condition.syntax() == node)
    }) || ast::WhileExpr::cast(owner.clone()).is_some_and(|item| {
        item.condition()
            .is_some_and(|condition| condition.syntax() == node)
    }) || ast::MatchExpr::cast(owner.clone()).is_some_and(|item| {
        item.expr()
            .is_some_and(|condition| condition.syntax() == node)
    }) || ast::ReturnExpr::cast(owner)
        .is_some_and(|item| item.expr().is_some_and(|value| value.syntax() == node));
    (direct && parens.expr().is_some()).then_some(Candidate {
        lint: &LINT,
        range: node.text_range(),
        message: "unnecessary parentheses around expression",
    })
}

#[cfg(test)]
#[path = "tests/unused_parens.rs"]
mod tests;
