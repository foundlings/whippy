//! Confirm that a written `push` call resolves to the standard `PathBuf`.
use ra_ap_syntax::{SourceFile, ast};
use whippy_evidence::{Answer, Definition, Origin, Owner, Reason, Span};

use crate::extraction::Sema;

pub fn of(sema: &Sema<'_>, source: &SourceFile, span: Span) -> Result<Answer, Reason> {
    let call = crate::answer::node::<ast::MethodCallExpr>(source, span).ok_or(Reason::NoNode)?;
    if call.name_ref().is_none_or(|name| name.text() != "push") {
        return Ok(Answer::Holds(false));
    }
    let Definition::Method {
        name,
        owner: Owner::Inherent {
            origin: Origin::Builtin,
            path,
        },
    } = crate::definition::method(sema, &call).ok_or(Reason::Unresolved)?
    else {
        return Ok(Answer::Holds(false));
    };
    Ok(Answer::Holds(name == "push" && path == "path::PathBuf"))
}
