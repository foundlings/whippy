//! Built-in reference adjustments at written arguments and receivers.
use ra_ap_hir::{Adjust, AutoBorrow, CallableKind, Semantics};
use ra_ap_ide_db::RootDatabase;
use ra_ap_syntax::{AstNode, SourceFile, ast};
use whippy_evidence::{Answer, Reason, Span};

use crate::answer::node;

fn reference_parameter(sema: &Semantics<'_, RootDatabase>, argument: &ast::Expr) -> Option<bool> {
    let list = ast::ArgList::cast(argument.syntax().parent()?)?;
    let index = list.args().position(|arg| arg == *argument)?;
    let call = list.syntax().parent()?;
    let parameters = if let Some(call) = ast::CallExpr::cast(call.clone()) {
        let callable = sema.resolve_expr_as_callable(&call.expr()?)?;
        let CallableKind::Function(function) = callable.kind() else {
            return Some(false);
        };
        function.assoc_fn_params(sema.db)
    } else {
        let call = ast::MethodCallExpr::cast(call)?;
        sema.resolve_method_call(&call)?
            .params_without_self(sema.db)
    };
    // Use the declared type. A generic by-value parameter can be instantiated
    // with a reference without requiring the caller to pass a reference.
    Some(parameters.get(index)?.ty().is_reference())
}

pub fn of(
    sema: &Semantics<'_, RootDatabase>,
    source: &SourceFile,
    span: Span,
) -> Result<Answer, Reason> {
    let argument = node::<ast::Expr>(source, span).ok_or(Reason::NoNode)?;
    let mut written = argument.clone();
    while let ast::Expr::ParenExpr(paren) = written {
        written = paren.expr().ok_or(Reason::NoNode)?;
    }
    let ast::Expr::RefExpr(borrow) = &written else {
        return Err(Reason::NoNode);
    };
    if borrow.raw_token().is_some() {
        return Ok(Answer::Holds(false));
    }
    let parent = argument.syntax().parent().ok_or(Reason::NoNode)?;
    if !ast::ArgList::can_cast(parent.kind()) {
        return crate::borrow_receiver::of(sema, &argument, &written, borrow, &parent);
    }
    let adjustments = sema
        .expr_adjustments(&argument)
        .or_else(|| sema.expr_adjustments(&written))
        .ok_or(Reason::UnknownType)?;
    let (derefs, reborrow) = match adjustments.split_last() {
        Some((last, before)) if matches!(last.kind, Adjust::Borrow(AutoBorrow::Ref(_))) => {
            (before, true)
        },
        Some(_) | None => (adjustments.as_slice(), false),
    };
    let reference_removed = derefs.len() > usize::from(reborrow)
        && derefs.iter().all(|adjustment| {
            adjustment.source.is_reference() && matches!(adjustment.kind, Adjust::Deref(None))
        })
        && adjustments
            .last()
            .is_some_and(|adjustment| adjustment.target.is_reference());
    if !reference_removed {
        return Ok(Answer::Holds(false));
    }
    reference_parameter(sema, &argument)
        .map(Answer::Holds)
        .ok_or(Reason::Unresolved)
}
