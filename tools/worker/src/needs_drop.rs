use ra_ap_hir::{DropGlue, Semantics};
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
    match ty.drop_glue(db) {
        DropGlue::None => Ok(Answer::Holds(false)),
        DropGlue::HasDropGlue => Ok(Answer::Holds(true)),
        DropGlue::DependOnParams => Err(Reason::UnknownType),
    }
}
