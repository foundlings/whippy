use ra_ap_hir::{ModuleDef, Type};
use ra_ap_syntax::{SourceFile, ast, ast::HasArgList};
use whippy_evidence::{Answer, Reason, Span, StringKind, StringReference};

use crate::{answer::node, extraction::Sema};

fn string_kind(sema: &Sema<'_>, ty: &Type<'_>) -> Option<StringKind> {
    if ty.is_str() {
        return Some(StringKind::Str);
    }
    let adt = ty.as_adt()?;
    let path = crate::definition::builtin_path(sema.db, ModuleDef::Adt(adt))?;
    match path.as_str() {
        "string::String" => Some(StringKind::String),
        "borrow::Cow"
            if ty
                .type_arguments()
                .next()
                .is_some_and(|argument| argument.is_str()) =>
        {
            Some(StringKind::CowStr)
        },
        _ => None,
    }
}

pub fn of(sema: &Sema<'_>, source: &SourceFile, span: Span) -> Result<Answer, Reason> {
    let call = node::<ast::MethodCallExpr>(source, span).ok_or(Reason::NoNode)?;
    if call
        .name_ref()
        .is_none_or(|name| name.text() != "to_string")
        || call
            .arg_list()
            .is_none_or(|args| args.args().next().is_some())
    {
        return Ok(Answer::StringReference(None));
    }
    let function = sema.resolve_method_call(&call).ok_or(Reason::Unresolved)?;
    if !crate::definition::builtin_trait_method(sema.db, function, "string::ToString") {
        return Ok(Answer::StringReference(None));
    }
    let receiver = call.receiver().ok_or(Reason::NoNode)?;
    let ty = sema
        .type_of_expr(&receiver)
        .ok_or(Reason::UnknownType)?
        .original;
    if ty.contains_unknown() {
        return Err(Reason::UnknownType);
    }
    let mut depth = 0;
    let mut referent = ty;
    while let Some((inner, _)) = referent.as_reference() {
        if referent.is_mutable_reference() {
            return Ok(Answer::StringReference(None));
        }
        depth += 1;
        referent = inner;
    }
    if depth < 2 {
        return Ok(Answer::StringReference(None));
    }
    Ok(Answer::StringReference(
        string_kind(sema, &referent).map(|kind| StringReference { depth, kind }),
    ))
}
