//! Prove that a written dereference or shared reborrow cannot call custom Deref.
use ra_ap_hir::{Adjust, AutoBorrow, ModuleDef, Mutability, Type};
use ra_ap_syntax::{SourceFile, ast};
use whippy_evidence::{Answer, Reason, Span};

use crate::extraction::{Sema, ungroup};

pub fn of(sema: &Sema<'_>, source: &SourceFile, span: Span) -> Result<Answer, Reason> {
    let expr = crate::answer::node::<ast::Expr>(source, span).ok_or(Reason::NoNode)?;
    let safe = if let ast::Expr::RefExpr(reference) = &expr {
        if reference.mut_token().is_some() || reference.raw_token().is_some() {
            return Ok(Answer::Holds(false));
        }
        let operand = reference.expr().and_then(ungroup).ok_or(Reason::NoNode)?;
        matches!(&operand, ast::Expr::PathExpr(_))
            && sema.expr_adjustments(&expr).is_some_and(|steps| {
                let Some((borrow, derefs)) = steps.split_last() else {
                    return false;
                };
                !derefs.is_empty()
                    && matches!(
                        borrow.kind,
                        Adjust::Borrow(AutoBorrow::Ref(Mutability::Shared))
                    )
                    && derefs.iter().all(|step| {
                        matches!(step.kind, Adjust::Deref(_)) && builtin(sema, &step.source)
                    })
            })
    } else {
        let mut current = expr;
        while let ast::Expr::PrefixExpr(prefix) = current {
            if prefix.op_kind() != Some(ast::UnaryOp::Deref) {
                return Ok(Answer::Holds(false));
            }
            current = prefix.expr().and_then(ungroup).ok_or(Reason::NoNode)?;
            let ty = sema
                .type_of_expr(&current)
                .ok_or(Reason::UnknownType)?
                .original;
            if !builtin(sema, &ty) {
                return Ok(Answer::Holds(false));
            }
        }
        matches!(current, ast::Expr::PathExpr(_))
    };
    Ok(Answer::Holds(safe))
}

fn builtin(sema: &Sema<'_>, ty: &Type<'_>) -> bool {
    ty.is_reference()
        || ty.as_adt().is_some_and(|adt| {
            crate::definition::builtin_path(sema.db, ModuleDef::Adt(adt)).as_deref()
                == Some("boxed::Box")
        })
}
