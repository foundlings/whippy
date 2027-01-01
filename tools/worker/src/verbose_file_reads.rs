//! Resolve direct standard file reads into buffers.
use ra_ap_syntax::{SourceFile, ast};
use whippy_evidence::{Answer, Reason, Span};

use crate::iterator_maps::Sema;

pub fn of(sema: &Sema<'_>, source: &SourceFile, span: Span) -> Result<Answer, Reason> {
    let call = crate::answer::node::<ast::MethodCallExpr>(source, span).ok_or(Reason::NoNode)?;
    let method = call.name_ref().ok_or(Reason::NoNode)?;
    let name = method.text();
    if !matches!(name, "read_to_end" | "read_to_string") {
        return Ok(Answer::Holds(false));
    }
    let Some(ast::Expr::PathExpr(_)) = call.receiver() else {
        return Ok(Answer::Holds(false));
    };
    let function = sema.resolve_method_call(&call).ok_or(Reason::Unresolved)?;
    if function.name(sema.db).as_str() != name || !crate::file_io::is_read_method(sema.db, function)
    {
        return Ok(Answer::Holds(false));
    }
    let receiver = call.receiver().ok_or(Reason::NoNode)?;
    let ty = sema
        .type_of_expr(&receiver)
        .ok_or(Reason::UnknownType)?
        .adjusted()
        .strip_references();
    Ok(Answer::Holds(crate::collection_use::standard(
        sema,
        &ty,
        &["fs::File", "fs::file::File"],
    )))
}
