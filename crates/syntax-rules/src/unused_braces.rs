//! Braces around one simple control-flow condition are unnecessary.
use ra_ap_syntax::{AstNode, SyntaxNode, ast};
use whippy_candidate::Candidate;
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "unused_braces",
    groups: &["unused"],
    default: Level::Warn,
};

fn simple(block: &ast::BlockExpr) -> bool {
    block.label().is_none()
        && block.unsafe_token().is_none()
        && block
            .stmt_list()
            .is_some_and(|list| list.statements().next().is_none() && list.tail_expr().is_some())
        && !block.syntax().text().to_string().contains('\n')
}

#[must_use]
pub fn check(node: &SyntaxNode) -> Option<Candidate> {
    let block = ast::BlockExpr::cast(node.clone())?;
    let owner = node.parent()?;
    let direct = ast::IfExpr::cast(owner.clone()).is_some_and(|item| {
        item.condition()
            .is_some_and(|condition| condition.syntax() == node)
    }) || ast::WhileExpr::cast(owner).is_some_and(|item| {
        item.condition()
            .is_some_and(|condition| condition.syntax() == node)
    });
    (direct && simple(&block)).then_some(Candidate {
        lint: &LINT,
        range: node.text_range(),
        message: "unnecessary braces around expression",
    })
}

#[cfg(test)]
#[path = "tests/unused_braces.rs"]
mod tests;
