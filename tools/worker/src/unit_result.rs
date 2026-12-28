use ra_ap_hir::{Adt, ModuleDef, Semantics};
use ra_ap_ide_db::RootDatabase;
use ra_ap_syntax::{SourceFile, ast};
use whippy_evidence::{Answer, Reason, Span};

pub(super) fn of(
    sema: &Semantics<'_, RootDatabase>,
    source: &SourceFile,
    span: Span,
) -> Result<Answer, Reason> {
    let expression = crate::answer::node::<ast::Expr>(source, span).ok_or(Reason::NoNode)?;
    let ty = sema
        .type_of_expr(&expression)
        .ok_or(Reason::UnknownType)?
        .original;
    let Some(adt) = ty.as_adt() else {
        return Ok(Answer::Holds(false));
    };
    if !matches!(adt, Adt::Enum(_)) {
        return Ok(Answer::Holds(false));
    }
    let krate = adt.module(sema.db).krate(sema.db);
    if !krate.is_builtin(sema.db) {
        return Ok(Answer::Holds(false));
    }
    let Some(path) = ModuleDef::Adt(adt).canonical_path(sema.db, krate.edition(sema.db)) else {
        return Ok(Answer::Holds(false));
    };
    let standard_result = path == "result::Result";
    let unit_success = ty
        .type_arguments()
        .next()
        .is_some_and(|success| success.is_unit());
    Ok(Answer::Holds(standard_result && unit_success))
}
