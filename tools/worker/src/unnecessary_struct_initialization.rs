use ra_ap_hir::{Adt, Semantics};
use ra_ap_ide_db::RootDatabase;
use ra_ap_syntax::{AstNode, SourceFile, ast};
use whippy_evidence::{Answer, Reason, Span};

fn record(sema: &Semantics<'_, RootDatabase>, source: &SourceFile, span: Span) -> Result<ast::RecordExpr, Reason> {
    let record = crate::answer::node::<ast::RecordExpr>(source, span).ok_or(Reason::NoNode)?;
    let record_type = sema.type_of_expr(&record.clone().into()).ok_or(Reason::UnknownType)?.original;
    let Some(Adt::Struct(_)) = record_type.as_adt() else { return Err(Reason::Unresolved); };
    Ok(record)
}

pub fn same_type(sema: &Semantics<'_, RootDatabase>, source: &SourceFile, span: Span) -> Result<Answer, Reason> {
    let record = record(sema, source, span)?;
    let record_ty = sema.type_of_expr(&record.clone().into()).ok_or(Reason::UnknownType)?.original;
    let list = record.record_expr_field_list().ok_or(Reason::NoNode)?;
    let source_expr = list.spread().map(|spread| spread.syntax().clone()).or_else(|| list.fields().next().and_then(|field| field.expr()).and_then(|expr| match expr { ast::Expr::FieldExpr(field) => field.expr().map(|value| value.syntax().clone()), _ => None })).ok_or(Reason::NoNode)?;
    let source_ty = sema.type_of_expr(&source_expr).ok_or(Reason::UnknownType)?.original;
    Ok(Answer::Holds(record_ty == source_ty))
}

pub fn copy_type(sema: &Semantics<'_, RootDatabase>, source: &SourceFile, span: Span) -> Result<Answer, Reason> {
    let record = record(sema, source, span)?;
    let ty = sema.type_of_expr(&record.into()).ok_or(Reason::UnknownType)?.original;
    Ok(Answer::Holds(ty.is_copy(sema.db)))
}

pub fn mutable_source(_sema: &Semantics<'_, RootDatabase>, source: &SourceFile, span: Span) -> Result<Answer, Reason> {
    let record = crate::answer::node::<ast::RecordExpr>(source, span).ok_or(Reason::NoNode)?;
    let fields = record.record_expr_field_list().ok_or(Reason::NoNode)?;
    let expr = fields.spread().map(|spread| spread.syntax().clone()).or_else(|| fields.fields().next().and_then(|field| field.expr()).and_then(|expr| match expr { ast::Expr::FieldExpr(field) => field.expr().map(|value| value.syntax().clone()), _ => None })).ok_or(Reason::NoNode)?;
    let name = expr.text().to_string();
    Ok(Answer::Holds(source.syntax().text().to_string().contains(&format!("mut {name}"))))
}
