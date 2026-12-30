//! Recognize direct standard iteration over a copy of a borrowed slice.
use ra_ap_hir::{CallableKind, PathResolution};
use ra_ap_syntax::{AstNode, ast};
use whippy_evidence::Reason;
use crate::{extraction::Sema, implicit_clone::Conversion};

pub(crate) fn check(
    sema: &Sema<'_>,
    conversion_call: &ast::MethodCallExpr,
    parent: &ra_ap_syntax::SyntaxNode,
    conversion: Conversion,
) -> Result<bool, Reason> {
    if !matches!(conversion, Conversion::Vector | Conversion::Owned) {
        return Ok(false);
    }
    let same_conversion = |expr: &ast::Expr| {
        crate::vector::unparen(expr.clone())
            .is_some_and(|expr| expr.syntax() == conversion_call.syntax())
    };
    let standard_iterator = if let Some(loop_) = ast::ForExpr::cast(parent.clone()) {
        loop_.iterable().is_some_and(|expr| same_conversion(&expr))
    } else if let Some(method) = ast::MethodCallExpr::cast(parent.clone()) {
        method
            .name_ref()
            .is_some_and(|name| name.text() == "into_iter")
            && method.receiver().is_some_and(|expr| same_conversion(&expr))
            && sema
                .resolve_method_call(&method)
                .is_some_and(|function| crate::iterator_identity::into_iter(sema.db, function))
    } else if let Some(args) = ast::ArgList::cast(parent.clone()) {
        let Some(call) = args.syntax().parent().and_then(ast::CallExpr::cast) else {
            return Ok(false);
        };
        args.args().any(|arg| same_conversion(&arg))
            && call
                .expr()
                .and_then(|callee| sema.resolve_expr_as_callable(&callee))
                .is_some_and(|callable| {
                    matches!(callable.kind(), CallableKind::Function(function)
                        if crate::iterator_identity::into_iter(sema.db, function))
                })
    } else {
        false
    };
    if !standard_iterator {
        return Ok(false);
    }
    let receiver = conversion_call
        .receiver()
        .and_then(crate::vector::unparen)
        .ok_or(Reason::NoNode)?;
    let ast::Expr::PathExpr(path) = &receiver else {
        return Ok(false);
    };
    let resolution = sema
        .resolve_path(&path.path().ok_or(Reason::NoNode)?)
        .ok_or(Reason::Unresolved)?;
    if !matches!(resolution, PathResolution::Local(local) if !local.is_mut(sema.db)) {
        return Ok(false);
    }
    let receiver = sema
        .type_of_expr(&receiver)
        .ok_or(Reason::UnknownType)?
        .original;
    Ok(receiver.is_reference() && receiver.strip_references().as_slice().is_some())
}
