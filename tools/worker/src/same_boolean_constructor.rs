use ra_ap_hir::{CallableKind, Semantics};
use ra_ap_ide_db::RootDatabase;
use ra_ap_syntax::{ast, SourceFile};
use whippy_evidence::{Answer, Reason, Span};

use crate::answer::node;

pub(crate) fn of(
    sema: &Semantics<'_, RootDatabase>,
    source: &SourceFile,
    first: Span,
    second: Span,
) -> Result<Answer, Reason> {
    let first_call = node::<ast::CallExpr>(source, first).ok_or(Reason::NoNode)?;
    let second_call = node::<ast::CallExpr>(source, second).ok_or(Reason::NoNode)?;
    let first_callee = first_call.expr().ok_or(Reason::NoNode)?;
    let second_callee = second_call.expr().ok_or(Reason::NoNode)?;
    let first_callable = sema
        .resolve_expr_as_callable(&first_callee)
        .ok_or(Reason::Unresolved)?;
    let second_callable = sema
        .resolve_expr_as_callable(&second_callee)
        .ok_or(Reason::Unresolved)?;
    let same = match (first_callable.kind(), second_callable.kind()) {
        (CallableKind::TupleStruct(first), CallableKind::TupleStruct(second)) => first == second,
        (
            CallableKind::TupleEnumVariant(first),
            CallableKind::TupleEnumVariant(second),
        ) => first == second,
        _ => false,
    };
    Ok(Answer::SameBooleanConstructor(same))
}
