//! Preserve explicit mutable access to manually dropped union members.
use crate::{
    answer::node, borrow_receiver::union_field, implicit_clone::builtin_type, iterator_maps::Sema,
};
use ra_ap_hir::{Adjust, Mutability};
use ra_ap_syntax::{AstNode, SourceFile, ast::Expr};
use whippy_evidence::{Answer, BorrowProjection, Reason, Span};

fn through_union(sema: &Sema<'_>, mut place: Expr) -> Result<bool, Reason> {
    #[expect(
        clippy::wildcard_enum_match_arm,
        reason = "Unknown projections cannot prove a union access"
    )]
    loop {
        place = match place {
            Expr::FieldExpr(field) => {
                if union_field(sema, &field)? {
                    return Ok(true);
                }
                field.expr()
            },
            Expr::IndexExpr(index) => index.base(),
            Expr::ParenExpr(group) => group.expr(),
            _ => return Ok(false),
        }
        .ok_or(Reason::NoNode)?;
    }
}

pub(crate) fn of(
    sema: &Sema<'_>,
    source: &SourceFile,
    span: Span,
    value: Span,
) -> Result<Answer, Reason> {
    let place = node::<Expr>(source, value).ok_or(Reason::NoNode)?;
    if through_union(sema, place)? {
        let start = node::<Expr>(source, span).ok_or(Reason::NoNode)?;
        let mut direct = true;
        for expr in start.syntax().ancestors().map_while(Expr::cast) {
            if sema.expr_adjustments(&expr).is_some_and(|steps| {
                steps.iter().any(|step| {
                    matches!(step.kind, Adjust::Deref(Some(op)) if op.0 == Mutability::Mut)
                        && builtin_type(sema, &step.source).as_deref()
                            == Some("mem::manually_drop::ManuallyDrop")
                })
            }) {
                return Ok(Answer::ProjectedBorrow(if direct {
                    BorrowProjection::ExplicitDeref
                } else {
                    BorrowProjection::DelayedDeref
                }));
            }
            direct &= matches!(
                expr.syntax().parent().and_then(Expr::cast),
                Some(Expr::ParenExpr(_))
            );
        }
    }
    Ok(Answer::ProjectedBorrow(BorrowProjection::Plain))
}
