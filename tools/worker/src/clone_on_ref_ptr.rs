use ra_ap_hir::{ModuleDef, Semantics};
use ra_ap_ide_db::RootDatabase;
use ra_ap_syntax::{SourceFile, ast::HasArgList};
use whippy_evidence::{Answer, Reason, Span};

pub fn of(
    sema: &Semantics<'_, RootDatabase>,
    source: &SourceFile,
    span: Span,
) -> Result<Answer, Reason> {
    let call = crate::extraction::call(source, span)?;
    if call.name_ref().is_none_or(|name| name.text() != "clone")
        || call
            .arg_list()
            .is_none_or(|arguments| arguments.args().next().is_some())
    {
        return Ok(Answer::Holds(false));
    }
    let function = sema
        .resolve_method_call(&call)
        .ok_or(Reason::Unresolved)?;
    if !crate::definition::builtin_trait_method(sema.db, function, "clone::Clone") {
        return Ok(Answer::Holds(false));
    }
    let receiver = call.receiver().ok_or(Reason::NoNode)?;
    let receiver_type = sema
        .type_of_expr(&receiver)
        .ok_or(Reason::UnknownType)?
        .original
        .strip_references();
    if receiver_type.is_unknown() {
        return Err(Reason::UnknownType);
    }
    let Some(adt) = receiver_type.as_adt() else {
        return Ok(Answer::Holds(false));
    };
    let Some(path) = crate::definition::builtin_path(sema.db, ModuleDef::Adt(adt)) else {
        return Ok(Answer::Holds(false));
    };
    Ok(Answer::Holds(matches!(
        path.as_str(),
        "rc::Rc" | "rc::Weak" | "sync::Arc" | "sync::Weak"
    )))
}
