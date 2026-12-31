//! Report a simple while predicate when its local names have no written mutation in the body.
use ra_ap_syntax::{AstNode, SyntaxNode, ast, ast::HasLoopBody};
use whippy_candidate::Candidate;
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::while_immutable_condition",
    groups: &["clippy::correctness", "clippy::default", "clippy::all"],
    default: Level::Deny,
};

use ra_ap_syntax::{Direction, ast::HasName};

#[must_use]
pub fn check(node: &SyntaxNode) -> Option<Candidate> {
    let loop_expr = ast::WhileExpr::cast(node.clone())?;
    let condition = loop_expr.condition()?;
    let body = loop_expr.loop_body()?;
    let mut names = Vec::new();
    for expr in condition.syntax().descendants().filter_map(ast::Expr::cast) {
        if let ast::Expr::PathExpr(path) = expr {
            let name = path.path()?.as_single_name_ref()?;
            if !declared(node, name.text()) {
                return None;
            }
            names.push(name);
        } else if !matches!(
            expr,
            ast::Expr::ParenExpr(_)
                | ast::Expr::Literal(_)
                | ast::Expr::PrefixExpr(_)
                | ast::Expr::BinExpr(_)
                | ast::Expr::FieldExpr(_)
        ) {
            return None;
        }
    }
    if names.is_empty() {
        return None;
    }
    for child in body.syntax().descendants() {
        let mut modified = false;
        let mut shadowed_only = true;
        crate::written_mutation::observe(&child, |name| {
            if names.iter().any(|id| id.text() == name) {
                modified = true;
                shadowed_only &= is_shadowed_mutable_borrow(&child, name);
            }
        });
        if modified && !shadowed_only {
            return None;
        }
    }
    Some(Candidate {
        lint: &LINT,
        range: condition.syntax().text_range(),
        message: "variables in the condition are not mutated in the loop body",
    })
}

fn is_shadowed_mutable_borrow(node: &SyntaxNode, name: &str) -> bool {
    let Some(reference) = ast::RefExpr::cast(node.clone()) else {
        return false;
    };
    if reference.mut_token().is_none()
        || !reference.expr().is_some_and(|expression| {
            ast::PathExpr::cast(expression.syntax().clone())
                .and_then(|path| path.path())
                .and_then(|path| path.as_single_name_ref())
                .is_some_and(|reference| reference.text() == name)
        })
    {
        return false;
    }

    let Some(statement_list) = reference
        .syntax()
        .ancestors()
        .find_map(ast::StmtList::cast)
    else {
        return false;
    };
    let reference_start = reference.syntax().text_range().start();
    statement_list
        .syntax()
        .descendants()
        .filter_map(ast::LetStmt::cast)
        .filter(|statement| {
            statement.syntax().parent().as_ref() == Some(statement_list.syntax())
                && statement.syntax().text_range().end() <= reference_start
        })
        .filter_map(|statement| {
            let pattern = statement.pat()?;
            let binding = ast::IdentPat::cast(pattern.syntax().clone())?;
            (binding.mut_token().is_some()
                && binding.name().is_some_and(|written| written.text() == name)
                && !statement.initializer().is_some_and(|initializer| {
                    initializer
                        .syntax()
                        .descendants()
                        .filter_map(ast::PathExpr::cast)
                        .filter_map(|path| path.path())
                        .filter_map(|path| path.as_single_name_ref())
                        .any(|written| written.text() == name)
                }))
            .then_some(statement)
        })
        .last()
        .is_some()
}

fn declared(node: &SyntaxNode, name: &str) -> bool {
    for scope in node.ancestors() {
        if let Some(function) = ast::Fn::cast(scope.clone()) {
            let Some(params) = function.param_list() else {
                return false;
            };
            return if name == "self" {
                params
                    .self_param()
                    .is_some_and(|receiver| receiver.mut_token().is_none())
            } else {
                params
                    .params()
                    .filter_map(|arg| arg.pat())
                    .any(|pat| binds(&pat, name))
            };
        }
        if scope
            .parent()
            .is_some_and(|parent| ast::StmtList::can_cast(parent.kind()))
            && scope
                .siblings(Direction::Prev)
                .skip(1)
                .filter_map(ast::LetStmt::cast)
                .filter_map(|local| local.pat())
                .any(|pat| binds(&pat, name))
        {
            return true;
        }
    }
    false
}

fn binds(pattern: &ast::Pat, name: &str) -> bool {
    pattern
        .syntax()
        .descendants()
        .filter_map(ast::IdentPat::cast)
        .any(|pat| pat.name().is_some_and(|id| id.text() == name))
}

#[cfg(test)]
#[path = "tests/while_immutable_condition.rs"]
mod tests;
