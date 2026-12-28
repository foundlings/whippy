//! A standard Box allocation is unnecessary when autoref borrows its contents.
use crate::{answer::node, definition};
use ra_ap_hir::{ModuleDef, Semantics};
use ra_ap_ide_db::RootDatabase;
use ra_ap_syntax::{SourceFile, ast};
use whippy_evidence::{Answer, Definition, Origin, Owner, Reason, Span};

pub fn of(
    sema: &Semantics<'_, RootDatabase>,
    source: &SourceFile,
    span: Span,
) -> Result<Answer, Reason> {
    let call = node::<ast::CallExpr>(source, span).ok_or(Reason::NoNode)?;
    let Some(Definition::Method {
        owner: Owner::Inherent {
            origin: Origin::Builtin,
            path,
        },
        name,
    }) = definition::call(sema, &call)
    else {
        return Ok(Answer::Holds(false));
    };
    if path != "boxed::Box" || name != "new" {
        return Ok(Answer::Holds(false));
    }
    let adjusted = sema
        .type_of_expr(&ast::Expr::CallExpr(call))
        .ok_or(Reason::UnknownType)?
        .adjusted();
    if adjusted.contains_unknown() {
        return Err(Reason::UnknownType);
    }
    Ok(Answer::Holds(adjusted.as_reference().is_some_and(
        |(inner, _)| {
            !inner.as_adt().is_some_and(|adt| {
                definition::builtin_path(sema.db, ModuleDef::Adt(adt)).as_deref()
                    == Some("boxed::Box")
            })
        },
    )))
}
