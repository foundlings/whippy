//! Report loops whose first operation exits through a failed let pattern.
use ra_ap_syntax::{AstNode, SyntaxNode, ast, ast::HasLoopBody};
use whippy_candidate::Candidate;
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::while_let_loop",
    groups: &["clippy::complexity", "clippy::default", "clippy::all"],
    default: Level::Warn,
};

#[must_use]
pub fn check(node: &SyntaxNode) -> Option<Candidate> {
    let body = ast::LoopExpr::cast(node.clone())?
        .loop_body()?
        .stmt_list()?;
    let first = body.syntax().children().next()?;
    let applies = if let Some(binding) = ast::LetStmt::cast(first.clone()) {
        let initializer = binding.initializer()?;
        if let Some(fallback) = binding.let_else() {
            plain_break(&fallback.block_expr()?) && !borrowed_guard(&initializer)
        } else {
            has_exit(&initializer)
        }
    } else if let Some(statement) = ast::ExprStmt::cast(first.clone()) {
        has_exit(&statement.expr()?)
    } else {
        has_exit(&ast::Expr::cast(first)?)
    };
    applies.then_some(Candidate {
        lint: &LINT,
        range: node.text_range(),
        message: "this loop could be written as a `while let` loop",
    })
}

fn has_exit(expr: &ast::Expr) -> bool {
    if let ast::Expr::IfExpr(branch) = expr {
        let Some(ast::Expr::LetExpr(condition)) = branch.condition() else {
            return false;
        };
        return matches!(branch.else_branch(), Some(ast::ElseBranch::Block(block)) if plain_break(&block))
            && condition
                .expr()
                .is_some_and(|value| !borrowed_guard(&value));
    }
    let ast::Expr::MatchExpr(branch) = expr else {
        return false;
    };
    let Some(list) = branch.match_arm_list() else {
        return false;
    };
    let mut arms = list.arms();
    let (Some(first), Some(second), None) = (arms.next(), arms.next(), arms.next()) else {
        return false;
    };
    first.guard().is_none()
        && second.guard().is_none()
        && second.expr().is_some_and(|value| {
            if let ast::Expr::BlockExpr(block) = value {
                plain_break(&block)
            } else {
                bare_break(&value)
            }
        })
        && branch.expr().is_some_and(|value| !borrowed_guard(&value))
}

fn borrowed_guard(expr: &ast::Expr) -> bool {
    expr.syntax()
        .descendants()
        .filter_map(ast::MethodCallExpr::cast)
        .filter_map(|call| call.name_ref())
        .any(|name| {
            matches!(
                name.text(),
                "lock"
                    | "try_lock"
                    | "read"
                    | "write"
                    | "borrow"
                    | "borrow_mut"
                    | "try_borrow"
                    | "try_borrow_mut"
            )
        })
}

fn plain_break(block: &ast::BlockExpr) -> bool {
    let Some(list) = block.stmt_list() else {
        return false;
    };
    let mut statements = list.statements();
    if let Some(tail) = list.tail_expr() {
        return statements.next().is_none() && bare_break(&tail);
    }
    let Some(ast::Stmt::ExprStmt(only)) = statements.next() else {
        return false;
    };
    statements.next().is_none() && only.expr().is_some_and(|value| bare_break(&value))
}

fn bare_break(value: &ast::Expr) -> bool {
    matches!(value, ast::Expr::BreakExpr(exit) if exit.expr().is_none() && exit.lifetime().is_none())
}

#[cfg(test)]
#[path = "tests/while_let_loop.rs"]
mod tests;
