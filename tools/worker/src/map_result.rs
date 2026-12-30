//! Keep call-site coercions when the mapped result fixes the type of its arguments.
use ra_ap_hir::{ModuleDef, PathResolution, Semantics};
use ra_ap_ide_db::RootDatabase;
use ra_ap_syntax::{
    AstNode, SourceFile,
    ast::{self, HasArgList},
};
use whippy_evidence::{Answer, Reason, Span};

/// An arm may finish borrowing a place before moving it. A closure captures
/// that place at construction, while the map receiver is still borrowed.
fn compatible_capture(
    sema: &Semantics<'_, RootDatabase>,
    value: &ast::Expr,
) -> Result<bool, Reason> {
    let matching = value
        .syntax()
        .ancestors()
        .skip(1)
        .find_map(ast::MatchExpr::cast)
        .ok_or(Reason::NoNode)?;
    let input = matching.expr().ok_or(Reason::NoNode)?;
    let ast::Expr::RefExpr(reference) = input else {
        return Ok(true);
    };
    let place = reference.expr().ok_or(Reason::NoNode)?;
    let Some(local) = crate::fallback_borrow::place_local(sema, place) else {
        return Ok(true);
    };
    for path in value.syntax().descendants().filter_map(ast::PathExpr::cast) {
        let resolution = sema
            .resolve_path(&path.path().ok_or(Reason::NoNode)?)
            .ok_or(Reason::Unresolved)?;
        if !matches!(resolution, PathResolution::Local(item) if item == local) {
            continue;
        }
        let parent = path.syntax().parent().ok_or(Reason::NoNode)?;
        let pattern = ast::LetExpr::cast(parent.clone())
            .and_then(|expr| expr.pat())
            .or_else(|| ast::LetStmt::cast(parent).and_then(|stmt| stmt.pat()));
        if reference.mut_token().is_some()
            || pattern.is_some_and(|pat| {
                pat.syntax()
                    .descendants()
                    .filter_map(ast::IdentPat::cast)
                    .any(|binding| binding.ref_token().is_some() && binding.mut_token().is_some())
            })
            || !crate::consumption::borrowed(sema, &ast::Expr::PathExpr(path))
        {
            return Ok(false);
        }
    }
    Ok(!crate::fallback_borrow::mutated(sema, value)?.contains(&local))
}

pub fn of(
    sema: &Semantics<'_, RootDatabase>,
    source: &SourceFile,
    span: Span,
) -> Result<Answer, Reason> {
    let expr = crate::answer::node::<ast::Expr>(source, span).ok_or(Reason::NoNode)?;
    let composite = !matches!(expr, ast::Expr::CallExpr(_));
    if composite && !compatible_capture(sema, &expr)? {
        return Ok(Answer::Holds(false));
    }
    let mut expressions = vec![expr];
    while let Some(expr) = expressions.pop() {
        let ty = sema.type_of_expr(&expr).ok_or(Reason::UnknownType)?;
        if ty.original.contains_unknown() {
            return Err(Reason::UnknownType);
        }
        if composite && ty.original.is_never() {
            continue;
        }
        if ty.has_adjustment() {
            return Ok(Answer::Holds(false));
        }
        if composite {
            if let ast::Expr::BlockExpr(block) = &expr {
                expressions.push(
                    block
                        .stmt_list()
                        .and_then(|list| list.tail_expr())
                        .ok_or(Reason::NoNode)?,
                );
            } else if let ast::Expr::TupleExpr(tuple) = &expr {
                expressions.extend(tuple.fields());
            } else if let ast::Expr::MatchExpr(matching) = &expr {
                for arm in matching.match_arm_list().ok_or(Reason::NoNode)?.arms() {
                    expressions.push(arm.expr().ok_or(Reason::NoNode)?);
                }
            } else if let ast::Expr::IfExpr(branch) = &expr {
                expressions.push(ast::Expr::BlockExpr(
                    branch.then_branch().ok_or(Reason::NoNode)?,
                ));
                expressions.push(match branch.else_branch().ok_or(Reason::NoNode)? {
                    ast::ElseBranch::Block(block) => ast::Expr::BlockExpr(block),
                    ast::ElseBranch::IfExpr(other) => ast::Expr::IfExpr(other),
                });
            } else if let ast::Expr::MacroExpr(mac) = &expr {
                let call = mac.macro_call().ok_or(Reason::NoNode)?;
                let Some(crate::vector::VectorArguments::Elements(array)) =
                    crate::vector::arguments(sema, &call)?
                else {
                    return Ok(Answer::Holds(false));
                };
                let ast::ArrayExprKind::ElementList(elements) = array.kind() else {
                    return Ok(Answer::Holds(false));
                };
                for element in elements {
                    if !matches!(element, ast::Expr::PathExpr(_) | ast::Expr::Literal(_)) {
                        return Ok(Answer::Holds(false));
                    }
                    expressions.push(element);
                }
            }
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
