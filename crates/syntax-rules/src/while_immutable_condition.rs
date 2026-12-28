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
        crate::written_mutation::observe(&child, |name| {
            modified |= names.iter().any(|id| id.text() == name);
        });
        if modified {
            return None;
        }
    }
    Some(Candidate {
        lint: &LINT,
        range: condition.syntax().text_range(),
        message: "variables in the condition are not mutated in the loop body",
    })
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
