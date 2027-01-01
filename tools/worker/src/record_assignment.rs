//! Resolve fields in a written record destructuring assignment.
use ra_ap_hir::{Adt, HasVisibility, PathResolution};
use ra_ap_syntax::ast;
use whippy_evidence::{Answer, Reason, RecordFields};

pub fn of(sema: &crate::extraction::Sema<'_>, record: &ast::RecordExpr) -> Result<Answer, Reason> {
    let path = record.path().ok_or(Reason::NoNode)?;
    let resolution = sema.resolve_path(&path).ok_or(Reason::Unresolved)?;
    let typed = sema
        .type_of_expr(&ast::Expr::RecordExpr(record.clone()))
        .ok_or(Reason::UnknownType)?
        .original;
    if typed.contains_unknown() {
        return Err(Reason::UnknownType);
    }
    let Some(Adt::Struct(item)) = typed.as_adt() else {
        return Ok(Answer::RecordFields(RecordFields::CompleteOther));
    };
    let resolved_item = match resolution {
        PathResolution::Def(ra_ap_hir::ModuleDef::Adt(Adt::Struct(item))) => item,
        PathResolution::Def(ra_ap_hir::ModuleDef::TypeAlias(_)) => item,
        _ => return Ok(Answer::RecordFields(RecordFields::CompleteOther)),
    };
    if resolved_item != item {
        return Ok(Answer::RecordFields(RecordFields::CompleteOther));
    }
    let scope = sema.scope(record.syntax()).ok_or(Reason::Unresolved)?;
    let fields = item.fields(sema.db);
    let mut missing = Vec::new();
    let mut required = false;
    for field in fields {
        let name = field.name(sema.db).display(sema.db).to_string();
        if record.record_expr_field_list().into_iter().flat_map(|list| list.fields()).any(|written| {
            sema.resolve_record_field(&written).is_some_and(|(resolved, _, _)| resolved == field)
        }) {
            continue;
        }
        if field.is_visible_from(sema.db, scope.module()) {
            missing.push(name);
        } else {
            required = true;
        }
    }
    let answer = if missing.is_empty() {
        if required { RecordFields::Required } else { RecordFields::CompleteStruct }
    } else if required {
        RecordFields::MissingWithRest(missing)
    } else {
        RecordFields::Missing(missing)
    };
    Ok(Answer::RecordFields(answer))
}
