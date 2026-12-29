//! Prove raw pointer identity, compatible mutability and a sized destination.
use ra_ap_hir::{LangItem, Semantics, Trait};
use ra_ap_ide_db::RootDatabase;
use ra_ap_syntax::{AstNode, ast};
use whippy_evidence::Reason;

pub fn check(sema: &Semantics<'_, RootDatabase>, cast: ast::CastExpr) -> Result<bool, Reason> {
    let operand = cast.expr().ok_or(Reason::NoNode)?;
    let input = sema
        .type_of_expr(&operand)
        .ok_or(Reason::UnknownType)?
        .original;
    let output = sema
        .type_of_expr(&ast::Expr::CastExpr(cast))
        .ok_or(Reason::UnknownType)?
        .original;
    if input.contains_unknown() || output.contains_unknown() {
        return Err(Reason::UnknownType);
    }
    let (Some((source, from_mutability)), Some((target, to_mutability))) =
        (input.as_raw_ptr(), output.as_raw_ptr())
    else {
        return Ok(false);
    };
    if from_mutability != to_mutability || source == target {
        return Ok(false);
    }
    let scope = sema.scope(operand.syntax()).ok_or(Reason::Unresolved)?;
    let sized = Trait::lang(sema.db, scope.krate(), LangItem::Sized).ok_or(Reason::Unresolved)?;
    Ok(target.impls_trait(sema.db, sized, &[]))
}
