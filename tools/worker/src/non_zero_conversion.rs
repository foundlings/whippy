//! Resolve standard NonZero::get conversions to their primitive target type.
use crate::{answer::node, extraction::Sema};
use ra_ap_hir::{ModuleDef, PathResolution};
use ra_ap_syntax::{SourceFile, ast, ast::HasArgList};
use whippy_evidence::{Answer, Reason, Span};

pub(crate) fn answer(sema: &Sema<'_>, source: &SourceFile, span: Span) -> Result<Answer, Reason> {
    let call = node::<ast::CallExpr>(source, span).ok_or(Reason::NoNode)?;
    let ast::Expr::PathExpr(function_path) = call.expr().ok_or(Reason::NoNode)? else {
        return Ok(Answer::Type(whippy_evidence::Type::Unknown));
    };
    let PathResolution::Def(ModuleDef::Function(function)) = sema
        .resolve_path(&function_path.path().ok_or(Reason::NoNode)?)
        .ok_or(Reason::Unresolved)?
    else {
        return Ok(Answer::Type(whippy_evidence::Type::Unknown));
    };
    if function.name(sema.db).as_str() != "from"
        || !crate::definition::builtin_trait_method(sema.db, function, "convert::From")
    {
        return Ok(Answer::Type(whippy_evidence::Type::Unknown));
    }
    let mut args = call.arg_list().ok_or(Reason::NoNode)?.args();
    let Some(ast::Expr::MethodCallExpr(get)) = args.next() else {
        return Ok(Answer::Type(whippy_evidence::Type::Unknown));
    };
    if args.next().is_some()
        || get.name_ref().is_none_or(|name| name.text() != "get")
        || get
            .arg_list()
            .is_none_or(|list| list.args().next().is_some())
    {
        return Ok(Answer::Type(whippy_evidence::Type::Unknown));
    }
    let receiver = get.receiver().ok_or(Reason::NoNode)?;
    let receiver_ty = sema
        .type_of_expr(&receiver)
        .ok_or(Reason::UnknownType)?
        .original;
    let Some(adt) = receiver_ty.as_adt() else {
        return Ok(Answer::Type(whippy_evidence::Type::Unknown));
    };
    if crate::definition::builtin_path(sema.db, ModuleDef::Adt(adt)).as_deref()
        != Some("num::nonzero::NonZero")
    {
        return Ok(Answer::Type(whippy_evidence::Type::Unknown));
    }
    let method = sema.resolve_method_call(&get).ok_or(Reason::Unresolved)?;
    if crate::string_facts::inherent_type(sema.db, method).and_then(|ty| ty.as_adt()) != Some(adt) {
        return Ok(Answer::Type(whippy_evidence::Type::Unknown));
    }
    let target = sema
        .type_of_expr(&ast::Expr::CallExpr(call))
        .ok_or(Reason::UnknownType)?
        .original;
    Ok(Answer::Type(crate::types::convert(sema.db, &target, 4)))
}
