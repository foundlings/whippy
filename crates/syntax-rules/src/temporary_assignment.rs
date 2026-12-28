//! A plain assignment modifies an inline tuple or record constructor.
use whippy_candidate::Candidate;
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::temporary_assignment",
    groups: &["clippy::complexity", "clippy::all", "clippy::default"],
    default: Level::Warn,
};

use crate::{
    assignment_syntax::{Assignment, index_number},
    tail_position::unparenthesized,
};
use ra_ap_syntax::{SyntaxNode, ast};

#[must_use]
#[expect(
    clippy::wildcard_enum_match_arm,
    reason = "Only field and index projections can establish a temporary assignment"
)]
pub fn check(node: &SyntaxNode) -> Option<Candidate> {
    let assignment = Assignment::lower(node)?;
    if !assignment.plain() {
        return None;
    }
    match assignment.target {
        ast::Expr::FieldExpr(field) => {
            field_value(&field)?;
        },
        ast::Expr::IndexExpr(index) => {
            indexable_temporary(&index)?;
        },
        _ => return None,
    }
    Some(Candidate {
        lint: &LINT,
        range: assignment.range,
        message: "assignment to temporary",
    })
}

#[expect(
    clippy::wildcard_enum_match_arm,
    reason = "Only tuple and record expressions establish direct fields"
)]
fn field_value(field: &ast::FieldExpr) -> Option<ast::Expr> {
    let name = field.name_ref()?;
    let base = literal_projection(field.expr()?)?;
    match base {
        ast::Expr::TupleExpr(tuple) => tuple.fields().nth(name.text().parse::<usize>().ok()?),
        ast::Expr::RecordExpr(record) => record
            .record_expr_field_list()?
            .fields()
            .find(|part| {
                part.name_ref()
                    .is_some_and(|part| part.text() == name.text())
            })?
            .expr(),
        _ => None,
    }
}

#[expect(
    clippy::wildcard_enum_match_arm,
    reason = "An index base must trace through a field or another index"
)]
fn indexable_temporary(index: &ast::IndexExpr) -> Option<ast::ArrayExpr> {
    // The root must be a tuple or record, so a standalone array is excluded.
    let base = unparenthesized(index.base()?)?;
    let base = match base {
        ast::Expr::FieldExpr(field) => field_value(&field),
        ast::Expr::IndexExpr(inner) => index_value(&inner),
        _ => None,
    }?;
    let ast::Expr::ArrayExpr(array) = unparenthesized(base)? else {
        return None;
    };
    Some(array)
}

fn index_value(index: &ast::IndexExpr) -> Option<ast::Expr> {
    let array = indexable_temporary(index)?;
    let offset = usize::try_from(index_number(&index.index()?)?).ok()?;
    match array.kind() {
        ast::ArrayExprKind::Repeat { initializer, .. } => initializer,
        ast::ArrayExprKind::ElementList(mut elements) => elements.nth(offset),
    }
}

#[expect(
    clippy::wildcard_enum_match_arm,
    reason = "Only written projections and tuple or record values provide evidence"
)]
fn literal_projection(expression: ast::Expr) -> Option<ast::Expr> {
    let expression = unparenthesized(expression)?;
    match expression {
        ast::Expr::FieldExpr(field) => unparenthesized(field_value(&field)?),
        ast::Expr::IndexExpr(index) => unparenthesized(index_value(&index)?),
        ast::Expr::TupleExpr(_) | ast::Expr::RecordExpr(_) => Some(expression),
        _ => None,
    }
}

#[cfg(test)]
#[path = "tests/temporary_assignment.rs"]
mod tests;
