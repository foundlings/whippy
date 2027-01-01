use ra_ap_hir::{ModuleDef, Mutability};
use ra_ap_syntax::{SourceFile, ast};
use whippy_evidence::{Answer, AnyBorrow, Reason, Span};

use crate::extraction::{Sema, ungroup};

pub fn of(sema: &Sema<'_>, source: &SourceFile, span: Span) -> Result<Answer, Reason> {
    let expression = crate::answer::node::<ast::Expr>(source, span).ok_or(Reason::NoNode)?;
    if !simple_place(&expression) {
        return Ok(Answer::AnyBorrow(None));
    }
    let info = sema.type_of_expr(&expression).ok_or(Reason::UnknownType)?;
    let Some((container, source_mutability)) = info.original.as_reference() else {
        return Ok(Answer::AnyBorrow(None));
    };
    if container
        .as_adt()
        .and_then(|adt| crate::definition::builtin_path(sema.db, ModuleDef::Adt(adt)))
        .as_deref()
        != Some("boxed::Box")
    {
        return Ok(Answer::AnyBorrow(None));
    }
    let Some(inner) = container.type_arguments().next() else {
        return Ok(Answer::AnyBorrow(None));
    };
    let Some(inner_trait) = inner.as_dyn_trait() else {
        return Ok(Answer::AnyBorrow(None));
    };
    if crate::definition::builtin_path(sema.db, ModuleDef::Trait(inner_trait)).as_deref()
        != Some("any::Any")
    {
        return Ok(Answer::AnyBorrow(None));
    }
    let adjusted = info.adjusted();
    let Some((target, target_mutability)) = adjusted.as_reference() else {
        return Ok(Answer::AnyBorrow(None));
    };
    let Some(target_trait) = target.as_dyn_trait() else {
        return Ok(Answer::AnyBorrow(None));
    };
    if crate::definition::builtin_path(sema.db, ModuleDef::Trait(target_trait)).as_deref()
        != Some("any::Any")
    {
        return Ok(Answer::AnyBorrow(None));
    }
    let borrowing = match (source_mutability, target_mutability) {
        (Mutability::Shared, Mutability::Shared) => AnyBorrow::Shared,
        (Mutability::Mut, Mutability::Shared) => AnyBorrow::MutableToShared,
        (Mutability::Mut, Mutability::Mut) => AnyBorrow::Mutable,
        (Mutability::Shared, Mutability::Mut) => return Ok(Answer::AnyBorrow(None)),
    };
    Ok(Answer::AnyBorrow(Some(borrowing)))
}

fn simple_place(expression: &ast::Expr) -> bool {
    match expression {
        ast::Expr::PathExpr(_) => true,
        ast::Expr::RefExpr(reference) => reference
            .expr()
            .and_then(ungroup)
            .is_some_and(|operand| matches!(operand, ast::Expr::PathExpr(_))),
        _ => false,
    }
}
