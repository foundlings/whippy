use ra_ap_hir::{ModuleDef, Mutability, Trait};
use ra_ap_syntax::{AstNode, SourceFile, ast};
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
    if !builtin_type(sema, &container, "boxed::Box") {
        return Ok(Answer::AnyBorrow(None));
    }
    let Some(inner) = container.type_arguments().next() else {
        return Ok(Answer::AnyBorrow(None));
    };
    let Some(inner_trait) = inner.as_dyn_trait() else {
        return Ok(Answer::AnyBorrow(None));
    };
    if !builtin_trait(sema, inner_trait, "any::Any") {
        return Ok(Answer::AnyBorrow(None));
    }
    let adjusted = info.adjusted();
    let Some((target, target_mutability)) = adjusted.as_reference() else {
        return Ok(Answer::AnyBorrow(None));
    };
    let Some(target_trait) = target.as_dyn_trait() else {
        return Ok(Answer::AnyBorrow(None));
    };
    if !builtin_trait(sema, target_trait, "any::Any") {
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

fn builtin_type(sema: &Sema<'_>, ty: &ra_ap_hir::Type<'_>, suffix: &str) -> bool {
    let Some(adt) = ty.as_adt() else {
        return false;
    };
    let krate = adt.module(sema.db).krate(sema.db);
    krate.is_builtin(sema.db)
        && ModuleDef::Adt(adt)
            .canonical_path(sema.db, krate.edition(sema.db))
            .is_some_and(|path| path.ends_with(suffix))
}

fn builtin_trait(sema: &Sema<'_>, item: Trait, suffix: &str) -> bool {
    let krate = item.module(sema.db).krate(sema.db);
    krate.is_builtin(sema.db)
        && ModuleDef::Trait(item)
            .canonical_path(sema.db, krate.edition(sema.db))
            .is_some_and(|path| path.ends_with(suffix))
}
