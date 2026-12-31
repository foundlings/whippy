//! Directly terminated blocks cannot execute their following statements.
use ra_ap_syntax::{AstNode, SyntaxNode, ast};
use whippy_candidate::Candidate;
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "unreachable_code",
    groups: &["unused"],
    default: Level::Warn,
};

#[must_use]
pub fn check(node: &SyntaxNode) -> Vec<Candidate> {
    let Some(list) = ast::StmtList::cast(node.clone()) else {
        return Vec::new();
    };
    let statements = list.statements().collect::<Vec<_>>();
    let mut candidates = Vec::new();
    let mut terminated = false;
    for statement in statements {
        if terminated {
            if matches!(statement, ast::Stmt::Item(_)) {
                continue;
            }
            let range = statement.syntax().text_range();
            candidates.push(Candidate {
                lint: &LINT,
                range,
                message: "unreachable code",
            });
            break;
        } else if direct_exit(&statement) {
            terminated = true;
        }
    }
    candidates
}

fn direct_exit(statement: &ast::Stmt) -> bool {
    let ast::Stmt::ExprStmt(statement) = statement else {
        return false;
    };
    let Some(expression) = statement.expr() else {
        return false;
    };
    #[expect(
        clippy::wildcard_enum_match_arm,
        reason = "Only direct control transfers and known diverging macros end a block"
    )]
    match expression {
        ast::Expr::ReturnExpr(_) | ast::Expr::BreakExpr(_) | ast::Expr::ContinueExpr(_) => true,
        ast::Expr::MacroExpr(expression) => {
            let text = expression.syntax().text().to_string();
            ["panic!", "todo!", "unreachable!", "unimplemented!"]
                .iter()
                .any(|name| text.trim_start().starts_with(name))
        },
        _ => false,
    }
}

#[cfg(test)]
#[path = "tests/unreachable_code.rs"]
mod tests;
