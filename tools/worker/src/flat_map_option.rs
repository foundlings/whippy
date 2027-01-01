//! Resolve standard Iterator::flat_map callbacks returning the standard Option type.

use ra_ap_hir::{ModuleDef, Semantics};
use ra_ap_ide_db::RootDatabase;
use ra_ap_syntax::{SourceFile, ast};
use whippy_evidence::{Answer, Reason, Span};

use crate::answer::node;

pub fn of(
    sema: &Semantics<'_, RootDatabase>,
    source: &SourceFile,
    span: Span,
) -> Result<Answer, Reason> {
    let call = node::<ast::MethodCallExpr>(source, span).ok_or(Reason::NoNode)?;
    if call.name_ref().ok_or(Reason::NoNode)?.text() != "flat_map" {
        return Ok(Answer::Holds(false));
    }
    let method = sema.resolve_method_call(&call).ok_or(Reason::Unresolved)?;
    if !crate::definition::builtin_trait_method(
        sema.db,
        method,
        "iter::traits::iterator::Iterator",
    ) {
        return Ok(Answer::Holds(false));
    }
    let mut arguments = call.arg_list().ok_or(Reason::NoNode)?.args();
    let callback = arguments.next().ok_or(Reason::NoNode)?;
    if arguments.next().is_some() {
        return Ok(Answer::Holds(false));
    }
    let callable = sema
        .resolve_expr_as_callable(&callback)
        .ok_or(Reason::Unresolved)?;
    let output = callable.return_type(sema.db);
    if output.contains_unknown() {
        return Err(Reason::UnknownType);
    }
    let standard_option = output.as_adt().is_some_and(|adt| {
        crate::definition::builtin_path(sema.db, ModuleDef::Adt(adt)).as_deref()
            == Some("option::Option")
    });
    Ok(Answer::Holds(standard_option))
}
