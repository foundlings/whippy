//! Written else blocks preceded by branches with explicit exits.
use ra_ap_syntax::{AstNode, TextRange, ast};
use whippy_candidate::Candidate;
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::redundant_else",
    groups: &["clippy::pedantic"],
    default: Level::Allow,
};

#[must_use]
pub fn check(initial: &ast::IfExpr) -> Option<Candidate> {
    let parent = initial.syntax().parent()?;
    if !ast::ExprStmt::can_cast(parent.kind()) && !ast::StmtList::can_cast(parent.kind()) {
        return None;
    }

    let mut branch = initial.clone();
    loop {
        if branch
            .condition()?
            .syntax()
            .descendants()
            .any(|part| ast::LetExpr::can_cast(part.kind()))
        {
            return None;
        }
        let then = branch.then_branch()?;
        if !exits(&then) {
            return None;
        }
        match branch.else_branch()? {
            ast::ElseBranch::IfExpr(next) => branch = next,
            ast::ElseBranch::Block(other) => {
                return Some(Candidate {
                    lint: &LINT,
                    range: TextRange::new(
                        then.syntax().text_range().end(),
                        other.syntax().text_range().end(),
                    ),
                    message: "redundant else block",
                });
            },
        }
    }
}

fn exits(block: &ast::BlockExpr) -> bool {
    if block.label().is_some() {
        return false;
    }
    let Some(body) = block.stmt_list() else {
        return false;
    };
    let last = body.tail_expr().or_else(|| {
        let ast::Stmt::ExprStmt(statement) = body.statements().last()? else {
            return None;
        };
        statement.expr()
    });
    matches!(
        last,
        Some(ast::Expr::ReturnExpr(_) | ast::Expr::BreakExpr(_) | ast::Expr::ContinueExpr(_))
    )
}

#[cfg(test)]
#[path = "tests/redundant_else.rs"]
mod tests;
