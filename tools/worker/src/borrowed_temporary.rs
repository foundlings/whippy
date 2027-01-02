use ra_ap_syntax::ast::HasArgList;
use ra_ap_hir::{CallableKind, ModuleDef, Type};
use ra_ap_syntax::{AstNode, SourceFile, ast};
use whippy_evidence::{Answer, Reason, Span};

use crate::extraction::Sema;

pub fn of(sema: &Sema<'_>, source: &SourceFile, span: Span) -> Result<Answer, Reason> {
    let call = crate::answer::node::<ast::MethodCallExpr>(source, span).ok_or(Reason::NoNode)?;
    let function = sema.resolve_method_call(&call).ok_or(Reason::Unresolved)?;
    let receiver = call.receiver().ok_or(Reason::NoNode)?;
    let Some(receiver_expression) = crate::extraction::ungroup(receiver.clone()) else {
        return Err(Reason::NoNode);
    };
    if !matches!(
        receiver_expression,
        ast::Expr::CallExpr(_) | ast::Expr::ArrayExpr(_) | ast::Expr::MethodCallExpr(_)
    ) {
        return Ok(Answer::Holds(false));
    }
    let receiver_type = sema
        .type_of_expr(&receiver)
        .ok_or(Reason::UnknownType)?
        .original;
    if receiver_type.is_reference() {
        return Ok(Answer::Holds(false));
    }
    if !supported_conversion(sema, &call, function, &receiver_type) {
        return Ok(Answer::Holds(false));
    }
    let Some(borrow) = call.syntax().parent().and_then(ast::RefExpr::cast) else {
        return Ok(Answer::Holds(false));
    };
    if borrow.mut_token().is_some() || borrow.raw_token().is_some() {
        return Ok(Answer::Holds(false));
    }
    let Some(arguments) = borrow.syntax().parent().and_then(ast::ArgList::cast) else {
        return Ok(Answer::Holds(false));
    };
    let Some(index) = arguments
        .args()
        .position(|argument| argument.syntax() == borrow.syntax())
    else {
        return Ok(Answer::Holds(false));
    };
    let Some(ast::Expr::CallExpr(consumer)) = arguments.syntax().parent().and_then(ast::Expr::cast)
    else {
        return Ok(Answer::Holds(false));
    };
    if consumer
        .arg_list()
        .is_none_or(|list| list.syntax() != arguments.syntax())
    {
        return Ok(Answer::Holds(false));
    }
    let Some(callable) = consumer
        .expr()
        .and_then(|callee| sema.resolve_expr_as_callable(&callee))
    else {
        return Err(Reason::Unresolved);
    };
    let CallableKind::Function(consumer_function) = callable.kind() else {
        return Ok(Answer::Holds(false));
    };
    if !consumer_function
        .assoc_fn_params(sema.db)
        .get(index)
        .is_some_and(|parameter| parameter.ty().is_reference())
    {
        return Ok(Answer::Holds(false));
    }
    let Some(borrow_type) = sema.type_of_expr(&ast::Expr::RefExpr(borrow)) else {
        return Err(Reason::UnknownType);
    };
    Ok(Answer::Holds(
        borrow_type
            .original
            .as_reference()
            .is_some_and(|(inner, mutability)| {
                mutability == ra_ap_hir::Mutability::Shared
                    && inner == receiver_type.strip_references()
            }),
    ))
}

fn supported_conversion(
    sema: &Sema<'_>,
    call: &ast::MethodCallExpr,
    function: ra_ap_hir::Function,
    receiver: &Type<'_>,
) -> bool {
    let method = function.name(sema.db);
    let name = method.as_str();
    let standard_trait = match name {
        "to_owned" => "borrow::ToOwned",
        "to_string" => "string::ToString",
        "to_os_string" | "to_path_buf" => "",
        _ => return false,
    };
    if !standard_trait.is_empty() {
        return crate::definition::builtin_trait_method(sema.db, function, standard_trait)
            && supported_receiver(sema, receiver);
    }
    if !function.module(sema.db).krate(sema.db).is_builtin(sema.db) {
        return false;
    }
    let owner = crate::string_facts::inherent_type(sema.db, function);
    match (name, owner) {
        ("to_path_buf", Some(owner)) => {
            builtin_type_path(sema, receiver).as_deref() == Some("path::PathBuf")
                && builtin_type_path(sema, &owner).as_deref() == Some("path::Path")
                && call
                    .name_ref()
                    .is_some_and(|method| method.text() == "to_path_buf")
        },
        ("to_os_string", Some(owner)) => {
            builtin_type_path(sema, receiver).as_deref() == Some("ffi::os_str::OsString")
                && builtin_type_path(sema, &owner).as_deref() == Some("ffi::os_str::OsStr")
        },
        _ => false,
    }
}

fn supported_receiver(sema: &Sema<'_>, receiver: &Type<'_>) -> bool {
    if receiver.as_array(sema.db).is_some() {
        return true;
    }
    matches!(
        builtin_type_path(sema, receiver).as_deref(),
        Some("ffi::c_str::CString" | "ffi::os_str::OsString" | "path::PathBuf" | "string::String")
    )
}

fn builtin_type_path(sema: &Sema<'_>, ty: &Type<'_>) -> Option<String> {
    let adt = ty.as_adt()?;
    crate::definition::builtin_path(sema.db, ModuleDef::Adt(adt))
}
