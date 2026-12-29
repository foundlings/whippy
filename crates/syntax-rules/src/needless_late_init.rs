//! Report a simple uninitialized local assigned by every branch of a following conditional.
use ra_ap_syntax::{AstNode, SyntaxNode, ast, ast::HasName};
use whippy_candidate::Candidate;
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::needless_late_init",
    groups: &["clippy::default", "clippy::style", "clippy::all"],
    default: Level::Warn,
};

use crate::{assignment_syntax::Assignment, tail_position::unparenthesized};
use ra_ap_syntax::ast::HasAttrs;

#[must_use]
pub fn check(node: &SyntaxNode) -> Option<Candidate> {
    let local = ast::LetStmt::cast(node.clone())?;
    if local.initializer().is_some() || local.attrs().next().is_some() {
        return None;
    }
    let ast::Pat::IdentPat(binding) = local.pat()? else {
        return None;
    };
    if binding.mut_token().is_some() || binding.ref_token().is_some() {
        return None;
    }
    let name = binding.name()?;
    let following = node.next_sibling()?;
    let expr = unparenthesized(if let Some(stmt) = ast::ExprStmt::cast(following.clone()) {
        stmt.expr()?
    } else {
        ast::Expr::cast(following)?
    })?;
    if !initializes(&expr, &name) {
        return None;
    }
    Some(Candidate {
        lint: &LINT,
        range: node.text_range(),
        message: "unneeded late initialization",
    })
}

fn initializes(expr: &ast::Expr, name: &ast::Name) -> bool {
    if let ast::Expr::IfExpr(branch) = expr {
        if branch.condition().is_none_or(|expr| {
            expr.syntax()
                .descendants()
                .any(|child| ast::LetExpr::can_cast(child.kind()))
        }) {
            return false;
        }
        let (Some(yes), Some(ast::ElseBranch::Block(no))) =
            (branch.then_branch(), branch.else_branch())
        else {
            return false;
        };
        return block_assigns(&yes, name) && block_assigns(&no, name);
    }
    if let ast::Expr::MatchExpr(branch) = expr {
        let Some(list) = branch.match_arm_list() else {
            return false;
        };
        return list.arms().next().is_some()
            && list.arms().all(|arm| {
                arm.expr().is_some_and(|value| {
                    if let ast::Expr::BlockExpr(block) = value {
                        block_assigns(&block, name)
                    } else {
                        assigns(&value, name)
                    }
                })
            });
    }
    assigns(expr, name)
}

fn block_assigns(block: &ast::BlockExpr, name: &ast::Name) -> bool {
    let Some(body) = block.stmt_list() else {
        return false;
    };
    let mut found = None;
    for stmt in body.statements() {
        if found.is_some() {
            return false;
        }
        if let ast::Stmt::LetStmt(ref local) = stmt
            && let Some(ast::Pat::IdentPat(binding)) = local.pat()
            && binding
                .name()
                .is_some_and(|other| other.text() != name.text())
        {
            continue;
        }
        let ast::Stmt::ExprStmt(stmt) = stmt else {
            return false;
        };
        found = stmt.expr();
    }
    if let Some(tail) = body.tail_expr() {
        return found.is_none() && assigns(&tail, name);
    }
    found.is_some_and(|value| assigns(&value, name))
}

fn assigns(expr: &ast::Expr, name: &ast::Name) -> bool {
    let Some(assignment) = Assignment::lower(expr.syntax()) else {
        return false;
    };
    let ast::Expr::PathExpr(path) = &assignment.target else {
        return false;
    };
    assignment.plain()
        && path
            .path()
            .and_then(|p| p.as_single_name_ref())
            .is_some_and(|id| id.text() == name.text())
}

#[cfg(test)]
#[path = "tests/needless_late_init.rs"]
mod tests;
