//! Confirm a push call whose receiver resolves to the standard `PathBuf`.
use ra_ap_hir::ModuleDef;
use ra_ap_syntax::{SourceFile, ast};
use whippy_evidence::{Answer, Reason, Span};

use crate::extraction::Sema;

pub fn of(sema: &Sema<'_>, source: &SourceFile, span: Span) -> Result<Answer, Reason> {
    let call = crate::answer::node::<ast::MethodCallExpr>(source, span).ok_or(Reason::NoNode)?;
    if call.name_ref().is_none_or(|name| name.text() != "push") {
        return Ok(Answer::Holds(false));
    }
    let receiver = call.receiver().ok_or(Reason::NoNode)?;
    let ty = sema
        .type_of_expr(&receiver)
        .ok_or(Reason::UnknownType)?
        .original;
    let Some(adt) = ty.as_adt() else {
        return Ok(Answer::Holds(false));
    };
    Ok(Answer::Holds(
        crate::definition::builtin_path(sema.db, ModuleDef::Adt(adt)).as_deref()
            == Some("path::PathBuf"),
    ))
}
