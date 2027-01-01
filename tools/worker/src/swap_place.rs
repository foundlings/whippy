//! Prove that a swap uses standard vector indexing or direct record fields.
use ra_ap_hir::{Adt, ModuleDef, Variant};
use ra_ap_syntax::{SourceFile, ast};
use whippy_evidence::{Answer, Reason, Span};

use crate::{answer::node, extraction::Sema};

pub fn vector(sema: &Sema<'_>, source: &SourceFile, span: Span) -> Result<Answer, Reason> {
    let base = node::<ast::Expr>(source, span).ok_or(Reason::NoNode)?;
    let ty = sema
        .type_of_expr(&base)
        .ok_or(Reason::UnknownType)?
        .original;
    let path = ty
        .as_adt()
        .and_then(|adt| crate::definition::builtin_path(sema.db, ModuleDef::Adt(adt)));
    Ok(Answer::Holds(path.as_deref() == Some("vec::Vec")))
}

pub fn record(sema: &Sema<'_>, source: &SourceFile, span: Span) -> Result<Answer, Reason> {
    let field = node::<ast::FieldExpr>(source, span).ok_or(Reason::NoNode)?;
    let base = field.expr().ok_or(Reason::NoNode)?;
    let mut ty = sema
        .type_of_expr(&base)
        .ok_or(Reason::UnknownType)?
        .original;
    if !ty.is_mutable_reference() {
        return Ok(Answer::Holds(false));
    }
    while let Some((inner, _)) = ty.as_reference() {
        if !ty.is_mutable_reference() {
            return Ok(Answer::Holds(false));
        }
        ty = inner;
    }
    let member = sema.resolve_field(&field).ok_or(Reason::Unresolved)?;
    let Some(Adt::Struct(record)) = ty.as_adt() else {
        return Ok(Answer::Holds(false));
    };
    Ok(Answer::Holds(member.left().is_some_and(|m| {
        m.parent_def(sema.db) == Variant::Struct(record)
    })))
}
