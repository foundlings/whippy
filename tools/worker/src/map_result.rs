//! Keep call-site coercions when the mapped result fixes the type of its arguments.
use ra_ap_hir::{ModuleDef, PathResolution, Semantics};
use ra_ap_ide_db::RootDatabase;
use ra_ap_syntax::{
    SourceFile,
    ast::{self, HasArgList},
};
use whippy_evidence::{Answer, Reason, Span};

pub fn of(
    sema: &Semantics<'_, RootDatabase>,
    source: &SourceFile,
    span: Span,
) -> Result<Answer, Reason> {
    let expr = crate::answer::node::<ast::Expr>(source, span).ok_or(Reason::NoNode)?;
    let mut expressions = vec![expr];
    while let Some(expr) = expressions.pop() {
        let ty = sema.type_of_expr(&expr).ok_or(Reason::UnknownType)?;
        if ty.original.contains_unknown() {
            return Err(Reason::UnknownType);
        }
        if ty.has_adjustment() {
            return Ok(Answer::Holds(false));
        }
        let ast::Expr::CallExpr(call) = expr else {
            continue;
        };
        let Some(ast::Expr::PathExpr(callee)) = call.expr() else {
            return Err(Reason::Unresolved);
        };
        let path = callee.path().ok_or(Reason::NoNode)?;
        let definition = sema.resolve_path(&path).ok_or(Reason::Unresolved)?;
        // A concrete return type insulates argument conversions from the outer Option.
        if let PathResolution::Def(ModuleDef::Function(function)) = definition {
            let result = function.ret_type(sema.db);
            if !result.contains_unknown() && result.generic_params(sema.db).is_empty() {
                continue;
            }
        }
        expressions.extend(call.arg_list().ok_or(Reason::NoNode)?.args());
    }
    Ok(Answer::Holds(true))
}

pub fn function_item(
    sema: &Semantics<'_, RootDatabase>,
    source: &SourceFile,
    span: Span,
) -> Result<Answer, Reason> {
    let call = crate::answer::node::<ast::CallExpr>(source, span).ok_or(Reason::NoNode)?;
    let Some(ast::Expr::PathExpr(callee)) = call.expr() else {
        return Ok(Answer::Holds(false));
    };
    let path = callee.path().ok_or(Reason::NoNode)?;
    let PathResolution::Def(ModuleDef::Function(function)) =
        sema.resolve_path(&path).ok_or(Reason::Unresolved)?
    else {
        return Ok(Answer::Holds(false));
    };
    let mut args = call.arg_list().ok_or(Reason::NoNode)?.args();
    let arg = args.next().ok_or(Reason::NoNode)?;
    let info = sema.type_of_expr(&arg).ok_or(Reason::UnknownType)?;
    if info.original.contains_unknown() {
        return Err(Reason::UnknownType);
    }
    Ok(Answer::Holds(
        args.next().is_none()
            && !info.has_adjustment()
            && crate::forwarding::safe_function(sema, function)?.is_some(),
    ))
}
