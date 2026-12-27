//! Standard Clone identity, the copied type and receiver adjustments.
use ra_ap_hir::{Adjust, AsAssocItem, AssocItemContainer, AutoBorrow, CallableKind, Semantics};
use ra_ap_ide_db::RootDatabase;
use ra_ap_syntax::{AstNode, SourceFile, ast};
use whippy_evidence::{Answer, Reason, Span};

use crate::answer::node;

fn borrowed_receiver(
    sema: &Semantics<'_, RootDatabase>,
    mut expression: ast::Expr,
) -> Result<bool, Reason> {
    while let Some(paren) = expression.syntax().parent().and_then(ast::ParenExpr::cast) {
        expression = ast::Expr::ParenExpr(paren);
    }
    let Some(outer) = expression
        .syntax()
        .parent()
        .and_then(ast::MethodCallExpr::cast)
    else {
        return Ok(false);
    };
    if outer.receiver().as_ref() != Some(&expression) {
        return Ok(false);
    }
    sema.resolve_method_call(&outer).ok_or(Reason::Unresolved)?;
    // A resolved by-value call has no auto-borrow adjustment.
    Ok(sema
        .expr_adjustments(&expression)
        .is_some_and(|adjustments| {
            adjustments
                .iter()
                .any(|adjustment| matches!(adjustment.kind, Adjust::Borrow(AutoBorrow::Ref(_))))
        }))
}

pub fn of(
    sema: &Semantics<'_, RootDatabase>,
    source: &SourceFile,
    span: Span,
) -> Result<Answer, Reason> {
    let expression = node::<ast::Expr>(source, span).ok_or(Reason::NoNode)?;
    let function = if let ast::Expr::MethodCallExpr(call) = &expression {
        sema.resolve_method_call(call).ok_or(Reason::Unresolved)?
    } else if let ast::Expr::CallExpr(call) = &expression {
        let callee = call.expr().ok_or(Reason::NoNode)?;
        let callable = sema
            .resolve_expr_as_callable(&callee)
            .ok_or(Reason::Unresolved)?;
        let CallableKind::Function(function) = callable.kind() else {
            return Ok(Answer::Holds(false));
        };
        function
    } else {
        return Err(Reason::NoNode);
    };
    let db = sema.db;
    let standard = function.as_assoc_item(db).is_some_and(|item| {
        let owner = match item.container(db) {
            AssocItemContainer::Trait(owner) => Some(owner),
            AssocItemContainer::Impl(owner) => owner.trait_(db),
        };
        owner.is_some_and(|owner| {
            owner.name(db).as_str() == "Clone" && owner.module(db).krate(db).is_builtin(db)
        })
    });
    if !standard {
        return Ok(Answer::Holds(false));
    }
    let copied = sema
        .type_of_expr(&expression)
        .ok_or(Reason::UnknownType)?
        .original;
    if !copied.is_copy(db)
        || (matches!(expression, ast::Expr::MethodCallExpr(_)) && copied.is_reference())
    {
        return Ok(Answer::Holds(false));
    }
    Ok(Answer::Holds(!borrowed_receiver(sema, expression)?))
}
