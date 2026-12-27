//! Method item and receiver adjustment evidence for direct forwarding closures.
use ra_ap_hir::{Adjust, AutoBorrow, Semantics};
use ra_ap_ide_db::RootDatabase;
use ra_ap_syntax::{SourceFile, ast};
use whippy_evidence::{Answer, Reason, Span};

use crate::{
    answer::node,
    forwarding::{safe_function, ungroup},
};

type Sema<'db> = Semantics<'db, RootDatabase>;

fn same_receiver(sema: &Sema<'_>, receiver: &ast::Expr) -> Result<bool, Reason> {
    let info = sema.type_of_expr(receiver).ok_or(Reason::UnknownType)?;
    if info.original.contains_unknown() {
        return Err(Reason::UnknownType);
    }
    if info
        .adjusted
        .as_ref()
        .is_some_and(|adjusted| *adjusted != info.original)
    {
        return Ok(false);
    }
    // Reborrowing a reference at the same level and mutability preserves the
    // receiver type. Overloaded deref and pointer coercions do not.
    Ok(sema.expr_adjustments(receiver).is_none_or(|steps| {
        steps.iter().all(|step| {
            matches!(step.kind, Adjust::Borrow(AutoBorrow::Ref(_)))
                || (matches!(step.kind, Adjust::Deref(None)) && step.source.is_reference())
        })
    }))
}

pub fn of(sema: &Sema<'_>, source: &SourceFile, span: Span) -> Result<Answer, Reason> {
    let closure = node::<ast::ClosureExpr>(source, span).ok_or(Reason::NoNode)?;
    let body = ungroup(closure.body().ok_or(Reason::NoNode)?)?;
    let ast::Expr::MethodCallExpr(method) = &body else {
        return Err(Reason::NoNode);
    };
    let definition = sema.resolve_method_call(method).ok_or(Reason::Unresolved)?;
    let Some(function) = safe_function(sema, definition)? else {
        return Ok(Answer::Holds(false));
    };
    let parameters = function.param_list().ok_or(Reason::NoNode)?;
    let receiver = parameters.self_param().ok_or(Reason::NoNode)?;
    // An explicitly named or typed receiver can bind its lifetime in the
    // enclosing impl rather than on the method item.
    if receiver.lifetime().is_some() || receiver.ty().is_some() {
        return Ok(Answer::Holds(false));
    }
    let output = sema.type_of_expr(&body).ok_or(Reason::UnknownType)?;
    if output.has_adjustment() || output.original.contains_unknown() || output.original.is_never() {
        return Ok(Answer::Holds(false));
    }
    let receiver = ungroup(method.receiver().ok_or(Reason::NoNode)?)?;
    same_receiver(sema, &receiver).map(Answer::Holds)
}
