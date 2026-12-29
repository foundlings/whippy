//! Prove pointer mutability and a sized destination.
use ra_ap_hir::{LangItem, Semantics, Trait};
use ra_ap_ide_db::RootDatabase;
use ra_ap_syntax::{AstNode, ast};
use whippy_evidence::Reason;

pub fn check(sema: &Semantics<'_, RootDatabase>, cast: ast::CastExpr) -> Result<bool, Reason> {
    let operand = cast.expr().ok_or(Reason::NoNode)?;
    // Type inference can recover an unresolved call as the cast's target type.
    if let Some(ast::Expr::CallExpr(call)) = crate::pointers::ungroup(operand.clone())
        && sema
            .resolve_expr_as_callable(&call.expr().ok_or(Reason::NoNode)?)
            .is_none()
    {
        return Err(Reason::Unresolved);
    }
    let input = sema
        .type_of_expr(&operand)
        .ok_or(Reason::UnknownType)?
        .original;
    let output = sema
        .type_of_expr(&ast::Expr::CastExpr(cast))
        .ok_or(Reason::UnknownType)?
        .original;
    if output.contains_unknown() {
        return Err(Reason::UnknownType);
    }
    let Some((target, to_mutability)) = output.as_raw_ptr() else {
        return Ok(false);
    };
    let from_mutability = if input.contains_unknown() {
        crate::pointers::inferred_null_mutability(sema, operand.clone())
            .ok_or(Reason::UnknownType)?
    } else if let Some((_, mutability)) = input.as_raw_ptr() {
        mutability
    } else {
        return Ok(false);
    };
    if from_mutability != to_mutability {
        return Ok(false);
    }
    let scope = sema.scope(operand.syntax()).ok_or(Reason::Unresolved)?;
    let sized = Trait::lang(sema.db, scope.krate(), LangItem::Sized).ok_or(Reason::Unresolved)?;
    Ok(target.impls_trait(sema.db, sized, &[]))
}
