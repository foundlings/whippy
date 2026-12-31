//! A plain assignment reads and writes the same stable place.
use whippy_candidate::Candidate;
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::self_assignment",
    groups: &["clippy::correctness", "clippy::all", "clippy::default"],
    default: Level::Deny,
};

use crate::assignment_syntax::{Assignment, index_number, local_name, same_place};
use crate::tail_position::unparenthesized;
use ra_ap_syntax::{AstNode, SyntaxNode, ast, ast::HasName};

#[must_use]
pub fn check(node: &SyntaxNode) -> Option<Candidate> {
    let assignment = Assignment::lower(node)?;
    (assignment.plain()
        && (same_place(&assignment.target, &assignment.value)
            || same_place_with_commuted_index(node, &assignment.target, &assignment.value)))
    .then_some(Candidate {
        lint: &LINT,
        range: assignment.range,
        message: "assignment to the same place",
    })
}

fn same_place_with_commuted_index(
    assignment: &SyntaxNode,
    left: &ast::Expr,
    right: &ast::Expr,
) -> bool {
    let (Some(left), Some(right)) = (
        unparenthesized(left.clone()),
        unparenthesized(right.clone()),
    ) else {
        return false;
    };
    match (&left, &right) {
        (ast::Expr::FieldExpr(left), ast::Expr::FieldExpr(right)) => {
            left.name_ref()
                .zip(right.name_ref())
                .is_some_and(|(left, right)| left.text() == right.text())
                && left.expr().zip(right.expr()).is_some_and(|(left, right)| {
                    same_place_with_commuted_index(assignment, &left, &right)
                })
        },
        (ast::Expr::PrefixExpr(left), ast::Expr::PrefixExpr(right))
            if left.op_kind() == Some(ast::UnaryOp::Deref)
                && right.op_kind() == Some(ast::UnaryOp::Deref) =>
        {
            left.expr().zip(right.expr()).is_some_and(|(left, right)| {
                same_place_with_commuted_index(assignment, &left, &right)
            })
        },
        (ast::Expr::IndexExpr(left), ast::Expr::IndexExpr(right)) => {
            left.base().zip(right.base()).is_some_and(|(left, right)| {
                same_place_with_commuted_index(assignment, &left, &right)
            }) && left
                .index()
                .zip(right.index())
                .is_some_and(|(left, right)| {
                    same_place(&left, &right)
                        || commuted_usize_addition(assignment, &left, &right)
                        || commuted_usize_addition(assignment, &right, &left)
                })
        },
        _ => same_place(&left, &right),
    }
}

fn commuted_usize_addition(assignment: &SyntaxNode, left: &ast::Expr, right: &ast::Expr) -> bool {
    let (Some(ast::Expr::BinExpr(left)), Some(ast::Expr::BinExpr(right))) = (
        unparenthesized(left.clone()),
        unparenthesized(right.clone()),
    ) else {
        return false;
    };
    if left.op_kind() != Some(ast::BinaryOp::ArithOp(ast::ArithOp::Add))
        || right.op_kind() != Some(ast::BinaryOp::ArithOp(ast::ArithOp::Add))
    {
        return false;
    }
    let (Some(left_local), Some(left_offset), Some(right_offset), Some(right_local)) =
        (left.lhs(), left.rhs(), right.lhs(), right.rhs())
    else {
        return false;
    };
    let Some(local) = local_name(&left_local) else {
        return false;
    };
    let Some(other_local) = local_name(&right_local) else {
        return false;
    };
    local == other_local
        && matches!(left_offset, ast::Expr::Literal(_))
        && matches!(right_offset, ast::Expr::Literal(_))
        && parameter_is_explicit_usize(assignment, &local)
        && index_number(&left_offset)
            .is_some_and(|left_offset| index_number(&right_offset) == Some(left_offset))
}

fn parameter_is_explicit_usize(assignment: &SyntaxNode, name: &str) -> bool {
    let Some(function) = assignment.ancestors().find_map(ast::Fn::cast) else {
        return false;
    };
    function.param_list().is_some_and(|parameters| {
        parameters.params().any(|parameter| {
            parameter
                .pat()
                .and_then(|pattern| ast::IdentPat::cast(pattern.syntax().clone()))
                .and_then(|pattern| pattern.name())
                .is_some_and(|local| local.text().trim_start_matches("r#") == name)
                && parameter
                    .ty()
                    .is_some_and(|ty| ty.syntax().text().to_string() == "usize")
        })
    })
}

#[cfg(test)]
#[path = "tests/self_assignment.rs"]
mod tests;
