//! An `if` whose whole body is another `if` can join both conditions.
use ra_ap_syntax::{AstNode, SyntaxKind, SyntaxNode, ast};
use whippy_candidate::Candidate;
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::collapsible_if",
    groups: &["clippy::style", "clippy::all"],
    default: Level::Warn,
};

/// The only statement of the block, when it is an `if` without `else` and
/// nothing, not even a comment, stands beside it.
fn only_if(block: &ast::BlockExpr) -> Option<ast::IfExpr> {
    let list = block.stmt_list()?;
    let commented = list
        .syntax()
        .children_with_tokens()
        .any(|element| element.kind() == SyntaxKind::COMMENT);
    let mut statements = list.statements();
    let expression = match (statements.next(), statements.next(), list.tail_expr()) {
        (None, _, Some(tail)) => tail,
        (Some(ast::Stmt::ExprStmt(statement)), None, None) => statement.expr()?,
        _ => return None,
    };
    let ast::Expr::IfExpr(inner) = expression else {
        return None;
    };
    let attributed = inner
        .syntax()
        .children()
        .any(|child| child.kind() == SyntaxKind::ATTR);
    (!commented && !attributed && inner.else_branch().is_none()).then_some(inner)
}

/// `chains` says whether `if let` conditions can be joined, which needs let chains.
#[must_use]
pub fn check(node: &SyntaxNode, chains: bool) -> Option<Candidate> {
    let outer = ast::IfExpr::cast(node.clone())?;
    if outer.else_branch().is_some() {
        return None;
    }
    let inner = only_if(&outer.then_branch()?)?;
    let binds = |condition: Option<ast::Expr>| {
        condition.is_some_and(|condition| {
            condition
                .syntax()
                .descendants()
                .any(|inside| ast::LetExpr::can_cast(inside.kind()))
        })
    };
    if !chains && (binds(outer.condition()) || binds(inner.condition())) {
        return None;
    }
    Some(Candidate {
        lint: &LINT,
        range: node.text_range(),
        message: "this `if` statement can be collapsed",
    })
}

#[cfg(test)]
#[path = "tests/collapsible_if.rs"]
mod tests;
