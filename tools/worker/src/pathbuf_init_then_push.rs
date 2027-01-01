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
    let definition = crate::definition::method(sema, &call).ok_or(Reason::Unresolved)?;
    let receiver = call.receiver().ok_or(Reason::NoNode)?;
    let ty = sema.type_of_expr(&receiver).ok_or(Reason::UnknownType)?.original;
    let Some(adt) = ty.as_adt() else {
        return Ok(Answer::Holds(false));
    };
    let owner = adt.module(sema.db).krate(sema.db);
    let path = ModuleDef::Adt(adt).canonical_path(sema.db, owner.edition(sema.db));
    let standard_type = owner.is_builtin(sema.db) && path.as_deref() == Some("std::path::PathBuf");
    let standard_method = matches!(definition, whippy_evidence::Definition::Method {
        owner: whippy_evidence::Owner::Inherent {
            origin: whippy_evidence::Origin::Builtin,
            ref path,
        },
        ref name,
    } if path == "std::path::PathBuf" && name == "push");
    Ok(Answer::Holds(standard_type && standard_method))
}
