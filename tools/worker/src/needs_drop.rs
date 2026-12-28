use ra_ap_hir::{Adt, LangItem, Semantics, StructKind, Trait};
use ra_ap_ide_db::RootDatabase;
use ra_ap_syntax::{SourceFile, ast};
use whippy_evidence::{Answer, Reason, Span};

use crate::answer::node;

pub fn of(
    sema: &Semantics<'_, RootDatabase>,
    source: &SourceFile,
    span: Span,
) -> Result<Answer, Reason> {
    let expression = node::<ast::Expr>(source, span).ok_or(Reason::NoNode)?;
    let ty = sema
        .type_of_expr(&expression)
        .ok_or(Reason::UnknownType)?
        .original;
    let db = sema.db;
    if ty.contains_unknown() {
        return Err(Reason::UnknownType);
    }
    if ty.is_copy(db) || ty.is_reference() || ty.is_raw_ptr() || ty.as_builtin().is_some() {
        return Ok(Answer::Holds(false));
    }
    let adt = ty.as_adt().ok_or(Reason::UnknownType)?;
    let krate = adt.module(db).krate(db);
    let drop_trait = Trait::lang(db, krate, LangItem::Drop).ok_or(Reason::Unresolved)?;
    if ty.impls_trait(db, drop_trait, &[]) {
        return Ok(Answer::Holds(true));
    }
    match adt {
        Adt::Struct(item) if item.kind(db) == StructKind::Unit => {
            Ok(Answer::Holds(false))
        }
        Adt::Struct(_) | Adt::Enum(_) | Adt::Union(_) => Err(Reason::UnknownType),
    }
}
