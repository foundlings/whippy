//! Compare iterator predicate and extraction operands by resolution.
use crate::iterator_maps::{
    Container, Sema, argument, bare, function_of, local_of, method_owner, one_parameter,
    ordinary_binding, resolved_type, simple_tail,
};
use ra_ap_hir::Local;
use ra_ap_syntax::{ast, ast::HasArgList};
use whippy_evidence::Reason;

pub(crate) fn applies(
    sema: &Sema<'_>,
    map: &ast::MethodCallExpr,
    owner: Option<Container>,
) -> Result<bool, Reason> {
    let ast::Expr::MethodCallExpr(search) = bare(map.receiver().ok_or(Reason::NoNode)?)? else {
        return Ok(false);
    };
    if !matches!(
        (search.name_ref().as_ref().map(ast::NameRef::text), owner),
        (Some("filter"), Some(Container::Iterator)) | (Some("find"), Some(Container::Option))
    ) || method_owner(sema, &search)? != Some(Container::Iterator)
    {
        return Ok(false);
    }
    let Some((test, predicate_arg)) = callback(sema, &search, Input::Predicate)? else {
        return Ok(false);
    };
    let Some((get, map_arg)) = callback(sema, map, Input::Mapped)? else {
        return Ok(false);
    };
    let source = method_owner(sema, &test)?;
    if !matches!(
        (test.name_ref().as_ref().map(ast::NameRef::text), source),
        (Some("is_some"), Some(Container::Option)) | (Some("is_ok"), Some(Container::Result))
    ) || method_owner(sema, &get)? != source
    {
        return Ok(false);
    }
    let left = test.receiver().ok_or(Reason::NoNode)?;
    let mut right = bare(get.receiver().ok_or(Reason::NoNode)?)?;
    if let ast::Expr::MethodCallExpr(adapter) = &right
        && adapter
            .arg_list()
            .ok_or(Reason::NoNode)?
            .args()
            .next()
            .is_none()
    {
        let name = adapter.name_ref().ok_or(Reason::NoNode)?;
        let standard = match name.text() {
            "as_ref" | "as_mut" | "as_deref" | "as_deref_mut" | "copied" | "cloned" => {
                method_owner(sema, adapter)? == source
            },
            "clone" | "to_owned" => {
                let method = sema
                    .resolve_method_call(adapter)
                    .ok_or(Reason::Unresolved)?;
                let path = if name.text() == "clone" {
                    "clone::Clone"
                } else {
                    "borrow::ToOwned"
                };
                crate::definition::builtin_trait_method(sema.db, method, path)
            },
            _ => false,
        };
        if standard {
            right = adapter.receiver().ok_or(Reason::NoNode)?;
        }
    }
    same_operand(sema, left, right, predicate_arg, map_arg)
}

#[derive(Clone, Copy)]
enum Input {
    Predicate,
    Mapped,
}

fn callback<'db>(
    sema: &Sema<'db>,
    method: &ast::MethodCallExpr,
    kind: Input,
) -> Result<Option<(ast::MethodCallExpr, Local<'db>)>, Reason> {
    let ast::Expr::ClosureExpr(closure) = argument(method)? else {
        return Ok(None);
    };
    let ast::Expr::MethodCallExpr(tail) =
        simple_tail(closure.body().ok_or(Reason::NoNode)?, false)?
    else {
        return Ok(None);
    };
    let mut pattern = one_parameter(&closure)?.pat().ok_or(Reason::NoNode)?;
    if let Input::Predicate = kind
        && let ast::Pat::RefPat(reference) = &pattern
    {
        pattern = reference.pat().ok_or(Reason::NoNode)?;
    }
    let Some(binding) = ordinary_binding(pattern) else {
        return Ok(None);
    };
    let local = sema.to_def(&binding).ok_or(Reason::Unresolved)?;
    Ok(Some((tail, local)))
}

fn unary_argument(call: &ast::CallExpr) -> Result<Option<ast::Expr>, Reason> {
    let mut inputs = call.arg_list().ok_or(Reason::NoNode)?.args();
    let first = inputs.next();
    Ok(if inputs.next().is_none() { first } else { None })
}

fn same_operand<'db>(
    sema: &Sema<'db>,
    mut left: ast::Expr,
    mut right: ast::Expr,
    predicate: Local<'db>,
    mapped: Local<'db>,
) -> Result<bool, Reason> {
    // Each step consumes at least one pair of syntax nodes.
    loop {
        left = bare(left)?;
        right = bare(right)?;
        let left_ty = resolved_type(sema, &left)?;
        let right_ty = resolved_type(sema, &right)?;
        if left_ty.strip_references() != right_ty.strip_references() {
            return Ok(false);
        }
        match (&left, &right) {
            (ast::Expr::PathExpr(_), ast::Expr::PathExpr(_)) => {
                return Ok(local_of(sema, &left)? == Some(predicate)
                    && local_of(sema, &right)? == Some(mapped));
            },
            (ast::Expr::CallExpr(a), ast::Expr::CallExpr(b)) => {
                let f = function_of(sema, &a.expr().ok_or(Reason::NoNode)?)?;
                if f.is_none() || f != function_of(sema, &b.expr().ok_or(Reason::NoNode)?)? {
                    return Ok(false);
                }
                let (Some(arg), Some(other)) = (unary_argument(a)?, unary_argument(b)?) else {
                    return Ok(false);
                };
                let arg_ty = sema
                    .type_of_expr(&arg)
                    .ok_or(Reason::UnknownType)?
                    .adjusted();
                let other_ty = sema
                    .type_of_expr(&other)
                    .ok_or(Reason::UnknownType)?
                    .adjusted();
                if arg_ty.contains_unknown() || other_ty.contains_unknown() {
                    return Err(Reason::UnknownType);
                }
                if arg_ty != other_ty {
                    return Ok(false);
                }
                left = arg;
                right = other;
            },
            (ast::Expr::FieldExpr(a), ast::Expr::FieldExpr(b)) => {
                if sema.resolve_field(a).ok_or(Reason::Unresolved)?
                    != sema.resolve_field(b).ok_or(Reason::Unresolved)?
                {
                    return Ok(false);
                }
                left = a.expr().ok_or(Reason::NoNode)?;
                right = b.expr().ok_or(Reason::NoNode)?;
            },
            (ast::Expr::PrefixExpr(a), ast::Expr::PrefixExpr(b))
                if a.op_kind() == Some(ast::UnaryOp::Deref)
                    && b.op_kind() == Some(ast::UnaryOp::Deref) =>
            {
                left = a.expr().ok_or(Reason::NoNode)?;
                right = b.expr().ok_or(Reason::NoNode)?;
            },
            (ast::Expr::PrefixExpr(a), ast::Expr::PathExpr(_))
                if a.op_kind() == Some(ast::UnaryOp::Deref) =>
            {
                let path = bare(a.expr().ok_or(Reason::NoNode)?)?;
                return Ok(local_of(sema, &path)? == Some(predicate)
                    && local_of(sema, &right)? == Some(mapped));
            },
            _ => return Ok(false),
        }
    }
}
