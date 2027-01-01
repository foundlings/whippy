//! An `if` whose whole body is another `if` can join both conditions.
use ra_ap_syntax::{AstNode, SyntaxKind, SyntaxNode, TextRange, ast};
use whippy_candidate::Candidate;
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::collapsible_if",
    groups: &["clippy::style", "clippy::all"],
    default: Level::Warn,
};

/// A comment before the sole expression can describe the nested condition.
fn only_if(block: &ast::BlockExpr) -> Option<ast::IfExpr> {
    let list = block.stmt_list()?;
    let leading_comment = list
        .syntax()
        .children_with_tokens()
        .take_while(|element| element.as_token().is_some())
        .any(|element| element.kind() == SyntaxKind::COMMENT);
    if leading_comment {
        return None;
    }
    let mut statements = list.statements();
    let mut expression = match (statements.next(), statements.next(), list.tail_expr()) {
        (None, _, Some(tail)) => tail,
        (Some(ast::Stmt::ExprStmt(statement)), None, None) => statement.expr()?,
        _ => return None,
    };
    loop {
        if expression
            .syntax()
            .children()
            .any(|child| child.kind() == SyntaxKind::ATTR)
        {
            return None;
        }
        if let ast::Expr::IfExpr(inner) = expression {
            return inner.else_branch().is_none().then_some(inner);
        }
        let ast::Expr::ParenExpr(group) = expression else {
            return None;
        };
        expression = group.expr()?;
    }
}

/// A source range and replacement in a machine-applicable suggestion.
pub struct Edit {
    pub range: TextRange,
    pub replacement: String,
}

/// `chains` says whether `if let` conditions can be joined, which needs let chains.
#[must_use]
pub fn machine_edits(_node: &SyntaxNode, _chains: bool) -> Option<Vec<Edit>> {
    None
}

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
