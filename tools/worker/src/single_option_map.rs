use crate::iterator_maps::{Sema, argument, method_owner, ordinary_binding, simple_tail};
use ra_ap_hir::PathResolution;
use ra_ap_syntax::{SourceFile, ast, ast::HasArgList};
use whippy_evidence::{Answer, Reason, Span};

pub fn of(sema: &Sema<'_>, source: &SourceFile, span: Span) -> Result<Answer, Reason> {
    let function = crate::answer::node::<ast::Fn>(source, span).ok_or(Reason::NoNode)?;
    let body = function.body().ok_or(Reason::NoNode)?;
    let tail = simple_tail(ast::Expr::BlockExpr(body), false)?;
    let ast::Expr::MethodCallExpr(call) = tail else {
        return Ok(Answer::Holds(false));
    };
    if call.name_ref().ok_or(Reason::NoNode)?.text() != "map"
        || !matches!(
            method_owner(sema, &call)?,
            Some(crate::iterator_maps::Container::Option)
        )
    {
        return Ok(Answer::Holds(false));
    }
    let receiver = call.receiver().ok_or(Reason::NoNode)?;
    let ast::Expr::PathExpr(path) = &receiver else {
        return Ok(Answer::Holds(false));
    };
    let PathResolution::Local(receiver_local) = sema
        .resolve_path(&path.path().ok_or(Reason::NoNode)?)
        .ok_or(Reason::Unresolved)?
    else {
        return Ok(Answer::Holds(false));
    };
    let parameters = function.param_list().ok_or(Reason::NoNode)?.params();
    let receiver_is_parameter = parameters.into_iter().any(|parameter| {
        parameter
            .pat()
            .and_then(ordinary_binding)
            .and_then(|binding| sema.to_def(&binding))
            == Some(receiver_local)
    });
    if !receiver_is_parameter {
        return Ok(Answer::Holds(false));
    }
    let callback = argument(&call)?;
    if matches!(callback, ast::Expr::PathExpr(_)) {
        return Ok(Answer::Holds(false));
    }
    if let ast::Expr::ClosureExpr(closure) = &callback {
        let body = closure.body().ok_or(Reason::NoNode)?;
        if let ast::Expr::CallExpr(call) = &body {
            let function_is_path = matches!(call.expr(), Some(ast::Expr::PathExpr(_)));
            let args_are_paths = call
                .arg_list()
                .is_some_and(|args| args.args().all(|arg| matches!(arg, ast::Expr::PathExpr(_))));
            if function_is_path && args_are_paths {
                return Ok(Answer::Holds(false));
            }
        }
        if let ast::Expr::MethodCallExpr(call) = &body {
            let receiver_is_path = matches!(call.receiver(), Some(ast::Expr::PathExpr(_)));
            let mut all_local_paths = true;
            for argument in call.arg_list().ok_or(Reason::NoNode)?.args() {
                let ast::Expr::PathExpr(path) = argument else {
                    all_local_paths = false;
                    break;
                };
                let resolution = sema
                    .resolve_path(&path.path().ok_or(Reason::NoNode)?)
                    .ok_or(Reason::Unresolved)?;
                if !matches!(resolution, PathResolution::Local(_)) {
                    all_local_paths = false;
                    break;
                }
            }
            if receiver_is_path && all_local_paths {
                return Ok(Answer::Holds(false));
            }
        }
    }
    Ok(Answer::Holds(true))
}
