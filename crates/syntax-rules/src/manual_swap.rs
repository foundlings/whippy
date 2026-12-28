//! Adjacent statements swap a pair of places through a temporary or XOR.
use whippy_candidate::Candidate;
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::manual_swap",
    groups: &["clippy::complexity", "clippy::all", "clippy::default"],
    default: Level::Warn,
};

use crate::{
    assignment_binding::{known_index_root, resolve},
    assignment_sequence::{const_context, declaration, next},
    assignment_syntax::{Assignment, local_name, mentions_local, same_place},
    msrv,
};
use ra_ap_syntax::{AstNode, SyntaxNode, ast};

#[must_use]
pub fn check(node: &SyntaxNode) -> Option<Candidate> {
    let first = ast::Stmt::cast(node.clone())?;
    let second = next(&first)?;
    let third = next(&second)?;
    let second_assignment = Assignment::statement(&second)?;
    let third_assignment = Assignment::statement(&third)?;
    if let Some((temporary, saved)) = declaration(&first) {
        if const_context(node) && !msrv::supports_at(node, (1, 85))
            || !second_assignment.plain()
            || !third_assignment.plain()
            || !same_place(&saved, &second_assignment.target)
            || !same_place(&second_assignment.value, &third_assignment.target)
            || local_name(&third_assignment.value).as_ref() != Some(&temporary)
            || mentions_local(&saved, &temporary)
        {
            return None;
        }
    } else {
        let first_assignment = Assignment::statement(&first)?;
        if [
            first_assignment.operator,
            second_assignment.operator,
            third_assignment.operator,
        ] != [Some(ast::ArithOp::BitXor); 3]
            || !same_place(&first_assignment.target, &second_assignment.value)
            || !same_place(&first_assignment.target, &third_assignment.target)
            || !same_place(&first_assignment.value, &second_assignment.target)
            || !same_place(&first_assignment.value, &third_assignment.value)
        {
            return None;
        }
    }
    replaceable(&second_assignment.target, &third_assignment.target).then_some(Candidate {
        lint: &LINT,
        range: first
            .syntax()
            .text_range()
            .cover(third.syntax().text_range()),
        message: "manual swap of two places",
    })
}

#[expect(
    clippy::wildcard_enum_match_arm,
    reason = "New expression forms cannot establish a stable place root"
)]
fn root_name(place: &ast::Expr) -> Option<String> {
    let place = crate::tail_position::unparenthesized(place.clone())?;
    match &place {
        ast::Expr::FieldExpr(field) => root_name(&field.expr()?),
        ast::Expr::IndexExpr(index) => root_name(&index.base()?),
        ast::Expr::PrefixExpr(prefix) if prefix.op_kind() == Some(ast::UnaryOp::Deref) => {
            root_name(&prefix.expr()?)
        },
        _ => local_name(&place),
    }
}

#[expect(
    clippy::wildcard_enum_match_arm,
    reason = "Only tuple and record initializers prove that fields are direct"
)]
fn replaceable(left: &ast::Expr, right: &ast::Expr) -> bool {
    if root_name(left)
        .zip(root_name(right))
        .is_some_and(|(l, r)| l != r)
    {
        return true;
    }
    match (left, right) {
        (ast::Expr::IndexExpr(left), ast::Expr::IndexExpr(right)) => {
            left.base()
                .zip(right.base())
                .is_some_and(|(l, r)| same_place(&l, &r) && known_index_root(&l))
                && !same_place(
                    &ast::Expr::IndexExpr(left.clone()),
                    &ast::Expr::IndexExpr(right.clone()),
                )
        },
        (ast::Expr::FieldExpr(left), ast::Expr::FieldExpr(right)) => {
            let Some((l, r)) = left.expr().zip(right.expr()) else {
                return false;
            };
            let Some((left, right)) = left.name_ref().zip(right.name_ref()) else {
                return false;
            };
            if !same_place(&l, &r) || left.text() == right.text() {
                return false;
            }
            let Some(initializer) = resolve(&l).and_then(|binding| binding.initializer()) else {
                return false;
            };
            match initializer {
                ast::Expr::TupleExpr(_) => {
                    left.text().parse::<usize>().is_ok() && right.text().parse::<usize>().is_ok()
                },
                ast::Expr::RecordExpr(record) => {
                    record.record_expr_field_list().is_some_and(|fields| {
                        [&left, &right].iter().all(|name| {
                            fields.fields().any(|field| {
                                field
                                    .name_ref()
                                    .is_some_and(|field| field.text() == name.text())
                            })
                        })
                    })
                },
                _ => false,
            }
        },
        _ => false,
    }
}

#[cfg(test)]
#[path = "tests/manual_swap.rs"]
mod tests;
