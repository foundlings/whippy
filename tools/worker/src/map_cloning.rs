//! Distinguish explicit reference copies, cloning a referent, and cloning a value.
use crate::{
    definition,
    iterator_maps::{
        Container, Sema, argument, bare, function_of, local_of, one_parameter, ordinary_binding,
        resolved_type, simple_tail,
    },
};
use ra_ap_hir::{Adjust, Function, Mutability};
use ra_ap_syntax::{AstNode, ast, ast::HasArgList};
use whippy_evidence::{Answer, Reason, Span};

#[derive(Clone, Copy)]
pub(crate) enum AsRefMap {
    Ordinary,
    UselessAsRef,
}

fn clone_function(sema: &Sema<'_>, function: Function) -> bool {
    function.name(sema.db).as_str() == "clone"
        && definition::builtin_trait_method(sema.db, function, "clone::Clone")
}

fn method_clone(
    sema: &Sema<'_>,
    call: &ast::MethodCallExpr,
    receiver: &ast::Expr,
) -> Result<bool, Reason> {
    Ok(clone_function(
        sema,
        sema.resolve_method_call(call).ok_or(Reason::Unresolved)?,
    ) && call
        .arg_list()
        .is_some_and(|args| args.args().next().is_none())
        && !sema.expr_adjustments(receiver).is_some_and(|steps| {
            steps
                .iter()
                .any(|step| matches!(step.kind, Adjust::Deref(Some(_))))
        }))
}

fn shared_reference(sema: &Sema<'_>, expr: &ast::Expr) -> Result<bool, Reason> {
    Ok(matches!(
        resolved_type(sema, expr)?.as_reference(),
        Some((_, Mutability::Shared))
    ))
}

fn explicit_clone_path(
    sema: &Sema<'_>,
    method: &ast::MethodCallExpr,
    path: &ast::Expr,
) -> Result<bool, Reason> {
    if !function_of(sema, path)?.is_some_and(|f| clone_function(sema, f)) {
        return Ok(false);
    }
    let receiver = method.receiver().ok_or(Reason::NoNode)?;
    let receiver_ty = resolved_type(sema, &receiver)?;
    let Some((referent, Mutability::Shared)) = receiver_ty
        .type_arguments()
        .next()
        .and_then(|ty| ty.as_reference())
    else {
        return Ok(false);
    };
    if referent.as_adt().is_some_and(|adt| {
        matches!(
            definition::builtin_path(sema.db, ra_ap_hir::ModuleDef::Adt(adt)).as_deref(),
            Some("rc::Rc" | "rc::Weak" | "sync::Arc" | "sync::Weak")
        )
    }) {
        return Ok(false);
    }
    let callable = sema
        .resolve_expr_as_callable(path)
        .ok_or(Reason::UnknownType)?;
    Ok(callable.return_type(sema.db) == referent)
}

pub(crate) fn of(
    sema: &Sema<'_>,
    call: &ast::MethodCallExpr,
    owner: Option<Container>,
    context: AsRefMap,
) -> Result<Answer, Reason> {
    let Some(owner) = owner else {
        return Ok(Answer::Holds(false));
    };
    if matches!(context, AsRefMap::Ordinary)
        && owner != Container::Iterator
        && matches!(bare(call.receiver().ok_or(Reason::NoNode)?)?,
            ast::Expr::MethodCallExpr(receiver) if receiver.name_ref().is_some_and(|name| name.text() == "as_ref"))
    {
        return Ok(Answer::Holds(false));
    }
    let arg = argument(call)?;
    let ast::Expr::ClosureExpr(closure) = arg else {
        return Ok(Answer::Holds(explicit_clone_path(sema, call, &arg)?));
    };
    let param = one_parameter(&closure)?.pat().ok_or(Reason::NoNode)?;
    let expr = simple_tail(closure.body().ok_or(Reason::NoNode)?, false)?;
    if let ast::Pat::RefPat(pat) = param {
        if pat.mut_token().is_some() {
            return Ok(Answer::Holds(false));
        }
        let Some(pat) = ordinary_binding(pat.pat().ok_or(Reason::NoNode)?) else {
            return Ok(Answer::Holds(false));
        };
        let input = sema.to_def(&pat).ok_or(Reason::Unresolved)?;
        let holds = if matches!(&expr, ast::Expr::PathExpr(_)) {
            local_of(sema, &expr)? == Some(input)
        } else if let ast::Expr::MethodCallExpr(clone) = &expr {
            let receiver = bare(clone.receiver().ok_or(Reason::NoNode)?)?;
            local_of(sema, &receiver)? == Some(input) && method_clone(sema, clone, &receiver)?
        } else if let ast::Expr::CallExpr(clone) = &expr {
            let path = bare(clone.expr().ok_or(Reason::NoNode)?)?;
            let mut args = clone.arg_list().ok_or(Reason::NoNode)?.args();
            let Some(argument) = args.next() else {
                return Ok(Answer::Holds(false));
            };
            args.next().is_none()
                && local_of(sema, &bare(argument)?)? == Some(input)
                && function_of(sema, &path)?.is_some_and(|function| clone_function(sema, function))
        } else {
            false
        };
        return Ok(Answer::Holds(holds));
    }
    let Some(binding) = ordinary_binding(param) else {
        return Ok(Answer::Holds(false));
    };
    let input = Some(sema.to_def(&binding).ok_or(Reason::Unresolved)?);
    #[expect(
        clippy::wildcard_enum_match_arm,
        reason = "other callback bodies do not prove explicit cloning"
    )]
    match expr {
        ast::Expr::PrefixExpr(deref) if deref.op_kind() == Some(ast::UnaryOp::Deref) => {
            let receiver = bare(deref.expr().ok_or(Reason::NoNode)?)?;
            Ok(Answer::Holds(
                local_of(sema, &receiver)? == input && shared_reference(sema, &receiver)?,
            ))
        },
        ast::Expr::MethodCallExpr(clone) => {
            let receiver = bare(clone.receiver().ok_or(Reason::NoNode)?)?;
            if local_of(sema, &receiver)? != input || !method_clone(sema, &clone, &receiver)? {
                return Ok(Answer::Holds(false));
            }
            match resolved_type(sema, &receiver)?.as_reference() {
                Some((_, mutability)) => Ok(Answer::Holds(mutability == Mutability::Shared)),
                None => {
                    let start = call
                        .receiver()
                        .ok_or(Reason::NoNode)?
                        .syntax()
                        .text_range()
                        .end();
                    Ok(Answer::Spans(vec![Span {
                        start: start.into(),
                        end: call.syntax().text_range().end().into(),
                    }]))
                },
            }
        },
        ast::Expr::CallExpr(clone) => {
            let path = bare(clone.expr().ok_or(Reason::NoNode)?)?;
            let mut args = clone.arg_list().ok_or(Reason::NoNode)?.args();
            let Some(arg) = args.next() else {
                return Ok(Answer::Holds(false));
            };
            if args.next().is_some() || local_of(sema, &bare(arg.clone())?)? != input {
                return Ok(Answer::Holds(false));
            }
            let ty = sema.type_of_expr(&arg).ok_or(Reason::UnknownType)?;
            Ok(Answer::Holds(
                ty.adjusted
                    .as_ref()
                    .is_none_or(|adjusted| adjusted == &ty.original)
                    && explicit_clone_path(sema, call, &path)?,
            ))
        },
        _ => Ok(Answer::Holds(false)),
    }
}
