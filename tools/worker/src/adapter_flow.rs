//! Typed checks for iterator flows that discard, filter or observe items.
use crate::{
    answer::node,
    definition,
    iterator_maps::{
        self, Container, Sema, argument, canonical_type, function_of, local_of, method_owner,
        one_parameter, resolved_type, simple_tail,
    },
};
use ra_ap_hir::ModuleDef;
use ra_ap_syntax::{AstNode, SourceFile, ast};
use whippy_evidence::{Reason, Span};

pub(crate) fn lines_filter_map_ok(
    sema: &Sema<'_>,
    call: &ast::MethodCallExpr,
    owner: Option<Container>,
) -> Result<bool, Reason> {
    if owner != Some(Container::Iterator) {
        return Ok(false);
    }
    let receiver = call.receiver().ok_or(Reason::NoNode)?;
    if !canonical_type(sema, &resolved_type(sema, &receiver)?, "io::Lines") {
        return Ok(false);
    }
    match call.name_ref().map(|name| name.text().to_string()).as_deref() {
        Some("flatten") => Ok(true),
        Some("filter_map" | "flat_map") => {
            let callback = argument(call)?;
            if let Some(function) = function_of(sema, &callback)? {
                return Ok(function.name(sema.db).as_str() == "ok"
                    && function.module(sema.db).krate(sema.db).is_builtin(sema.db));
            }
            let ast::Expr::ClosureExpr(closure) = callback else {
                return Ok(false);
            };
            let param = one_parameter(&closure)?;
            let Some(binding) = param.pat().and_then(|pattern| match pattern {
                ast::Pat::IdentPat(binding) => Some(binding),
                _ => None,
            }) else {
                return Ok(false);
            };
            let body = simple_tail(closure.body().ok_or(Reason::NoNode)?, false)?;
            let ast::Expr::MethodCallExpr(ok) = body else {
                return Ok(false);
            };
            let receiver = ok.receiver().ok_or(Reason::NoNode)?;
            let Some(local) = local_of(sema, &receiver)? else {
                return Ok(false);
            };
            Ok(ok.name_ref().is_some_and(|name| name.text() == "ok")
                && sema.to_def(&binding) == Some(local)
                && method_owner(sema, &ok)? == Some(Container::Result))
        },
        _ => Ok(false),
    }
}

pub(crate) fn suspicious_map(
    sema: &Sema<'_>,
    call: &ast::MethodCallExpr,
    owner: Option<Container>,
) -> Result<bool, Reason> {
    if owner != Some(Container::Iterator) {
        return Ok(false);
    }
    let Some(map) = iterator_maps::mapped_receiver(call)? else {
        return Ok(false);
    };
    if method_owner(sema, &map)? != Some(Container::Iterator) {
        return Ok(false);
    }
    let callback = argument(&map)?;
    let ast::Expr::ClosureExpr(closure) = callback else {
        return Ok(false);
    };
    let body = closure.body().ok_or(Reason::NoNode)?;
    let output = sema.type_of_expr(&body).ok_or(Reason::UnknownType)?;
    let text = body.syntax().text().to_string();
    Ok(!output.is_unit() && !text.contains("= ") && !text.contains("&mut"))
}

pub(crate) fn manual_try_fold(
    sema: &Sema<'_>,
    call: &ast::MethodCallExpr,
    owner: Option<Container>,
) -> Result<bool, Reason> {
    if owner != Some(Container::Iterator) {
        return Ok(false);
    }
    let mut arguments = call.arg_list().ok_or(Reason::NoNode)?.args();
    let Some(initial) = arguments.next() else {
        return Ok(false);
    };
    let Some(callback) = arguments.next() else {
        return Ok(false);
    };
    if arguments.next().is_some() || !matches!(callback, ast::Expr::ClosureExpr(_)) {
        return Ok(false);
    }
    let initial_type = resolved_type(sema, &initial)?;
    let Some(adt) = initial_type.as_adt() else {
        return Ok(false);
    };
    let Some(path) = definition::builtin_path(sema.db, ModuleDef::Adt(adt)) else {
        return Ok(false);
    };
    Ok(matches!(
        path.as_str(),
        "result::Result" | "option::Option" | "ops::control_flow::ControlFlow"
    ))
}

pub(crate) fn result_filter_map(
    sema: &Sema<'_>,
    call: &ast::MethodCallExpr,
    owner: Option<Container>,
) -> Result<bool, Reason> {
    if owner != Some(Container::Iterator) {
        return Ok(false);
    }
    let Some(filter) = iterator_maps::receiver_call(call)? else {
        return Ok(false);
    };
    if filter.name_ref().is_none_or(|name| name.text() != "filter")
        || method_owner(sema, &filter)? != Some(Container::Iterator)
    {
        return Ok(false);
    }
    let predicate = argument(&filter)?;
    let extraction = argument(call)?;
    Ok(result_callback(sema, &predicate, "is_ok")?
        && result_callback(sema, &extraction, "unwrap")?)
}

fn result_callback(sema: &Sema<'_>, callback: &ast::Expr, name: &str) -> Result<bool, Reason> {
    if let ast::Expr::PathExpr(_) = callback {
        let Some(function) = function_of(sema, callback)? else {
            return Ok(false);
        };
        let written = callback.syntax().text().to_string();
        return Ok(function.name(sema.db).as_str() == name
            && function.module(sema.db).krate(sema.db).is_builtin(sema.db)
            && written.contains("Result::"));
    }
    let ast::Expr::ClosureExpr(closure) = callback else {
        return Ok(false);
    };
    let body = simple_tail(closure.body().ok_or(Reason::NoNode)?, false)?;
    let ast::Expr::MethodCallExpr(method) = body else {
        return Ok(false);
    };
    if method.name_ref().is_none_or(|method_name| method_name.text() != name)
        || method_owner(sema, &method)? != Some(Container::Result)
    {
        return Ok(false);
    }
    let Some(receiver) = method.receiver() else {
        return Ok(false);
    };
    let parameter = one_parameter(&closure)?;
    let Some(ast::Pat::IdentPat(binding)) = parameter.pat() else {
        return Ok(false);
    };
    Ok(local_of(sema, &receiver)? == sema.to_def(&binding))
}

pub(crate) fn inspect_for_each(
    sema: &Sema<'_>,
    call: &ast::MethodCallExpr,
    owner: Option<Container>,
) -> Result<bool, Reason> {
    if owner != Some(Container::Iterator) {
        return Ok(false);
    }
    let Some(inspect) = iterator_maps::receiver_call(call)? else {
        return Ok(false);
    };
    Ok(inspect.name_ref().is_some_and(|name| name.text() == "inspect")
        && method_owner(sema, &inspect)? == Some(Container::Iterator))
}

pub(crate) fn manual_inspect(
    sema: &Sema<'_>,
    call: &ast::MethodCallExpr,
    owner: Option<Container>,
) -> Result<bool, Reason> {
    if !matches!(owner, Some(Container::Iterator | Container::Option | Container::Result)) {
        return Ok(false);
    }
    let callback = argument(call)?;
    let ast::Expr::ClosureExpr(closure) = callback else {
        return Ok(false);
    };
    let params = closure.param_list().ok_or(Reason::NoNode)?.params();
    let Some(param) = params.into_iter().next().and_then(|param| param.pat()) else {
        return Ok(false);
    };
    let ast::Pat::IdentPat(binding) = param else {
        return Ok(false);
    };
    let local = sema.to_def(&binding).ok_or(Reason::Unresolved)?;
    let parameter_type = local.ty(sema.db);
    if parameter_type.is_reference() {
        return Ok(false);
    }
    let body = closure.body().ok_or(Reason::NoNode)?;
    let ast::Expr::BlockExpr(block) = body else {
        return Ok(false);
    };
    if block.statements().next().is_none() {
        return Ok(false);
    }
    let Some(tail) = block.tail_expr() else {
        return Ok(false);
    };
    let Some(returned_type) = sema.type_of_expr(&tail) else {
        return Err(Reason::UnknownType);
    };
    Ok(local_of(sema, &tail)? == Some(local) && returned_type == parameter_type)
}

pub(crate) fn manual_flatten(
    sema: &Sema<'_>,
    source: &SourceFile,
    span: Span,
) -> Result<bool, Reason> {
    let Some(loop_expr) = node::<ast::ForExpr>(source, span) else {
        return Ok(false);
    };
    let Some(iterable) = loop_expr.iterable() else {
        return Ok(false);
    };
    let item_type = resolved_type(sema, &iterable)?.strip_references();
    let Some(item) = item_type
        .type_arguments()
        .next()
        .or_else(|| item_type.as_slice())
        .or_else(|| item_type.as_array(sema.db).map(|(element, _length)| element))
    else {
        return Ok(false);
    };
    let item = item.strip_references();
    Ok(canonical_type(sema, &item, "option::Option")
        || canonical_type(sema, &item, "result::Result"))
}
