//! Compare resolved field identities. An empty missing-field list alone can
//! also mean the record did not resolve.
use std::collections::HashSet;
use ra_ap_hir::{Adt, HasAttrs, HirFileId, Semantics};
use ra_ap_ide_db::RootDatabase;
use ra_ap_syntax::{SourceFile, ast};
use whippy_evidence::{Answer, Reason, Span};

pub fn of(
    sema: &Semantics<'_, RootDatabase>,
    source: &SourceFile,
    span: Span,
) -> Result<Answer, Reason> {
    let record = crate::answer::node::<ast::RecordExpr>(source, span).ok_or(Reason::NoNode)?;
    let fields = record.record_expr_field_list().ok_or(Reason::NoNode)?;
    let base = fields.spread().ok_or(Reason::NoNode)?;
    let ty = sema
        .type_of_expr(&record.clone().into())
        .ok_or(Reason::UnknownType)?
        .original;
    let Some(Adt::Struct(item)) = ty.as_adt() else {
        return Err(Reason::Unresolved);
    };
    let db = sema.db;
    if item.attrs(db).is_non_exhaustive()
        || !matches!(
            sema.source(item).ok_or(Reason::NoNode)?.file_id,
            HirFileId::FileId(_)
        )
        || sema
            .type_of_expr(&base)
            .ok_or(Reason::UnknownType)?
            .original
            .as_adt()
            != Some(Adt::Struct(item))
    {
        return Ok(Answer::Holds(false));
    }
    let declared = item.fields(db);
    if declared.len() != fields.fields().count() {
        return Ok(Answer::Holds(false));
    }
    let mut remaining: HashSet<_> = declared.into_iter().collect();
    for field in fields.fields() {
        let (resolved, _, _) = sema
            .resolve_record_field(&field)
            .ok_or(Reason::Unresolved)?;
        if !remaining.remove(&resolved) {
            return Ok(Answer::Holds(false));
        }
    }
    Ok(Answer::Holds(remaining.is_empty()))
}
