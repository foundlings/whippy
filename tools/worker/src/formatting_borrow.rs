//! Trait and Sized evidence for redundant references in formatting arguments.
use ra_ap_hir::{Adjust, Impl, ModuleDef, Semantics, Trait};
use ra_ap_ide_db::RootDatabase;
use ra_ap_syntax::{AstNode, SourceFile, ast};
use whippy_evidence::{Answer, DisplayReceiver, FormattingTrait, Reason, Span};

use crate::{definition::builtin_path, macro_operand::written_operand};

type Sema<'db> = Semantics<'db, RootDatabase>;

pub fn answer(
    sema: &Sema<'_>,
    source: &SourceFile,
    span: Span,
    formatting: FormattingTrait,
) -> Result<Answer, Reason> {
    let expression = written_operand(sema, source, span, |expr| {
        matches!(expr, ast::Expr::RefExpr(_)).then_some(expr)
    })
    .ok_or(Reason::NoNode)?;
    let db = sema.db;
    let scope = sema.scope(expression.syntax()).ok_or(Reason::Unresolved)?;
    let sized =
        Trait::lang(db, scope.krate(), ra_ap_hir::LangItem::Sized).ok_or(Reason::Unresolved)?;
    let mut current = expression;
    let mut removable = false;
    while let ast::Expr::RefExpr(reference) = &current {
        if reference.raw_token().is_some() {
            break;
        }
        let inner = reference.expr().ok_or(Reason::NoNode)?;
        let ty = sema
            .type_of_expr(&inner)
            .ok_or(Reason::UnknownType)?
            .original;
        if ty.contains_unknown() {
            return Err(Reason::UnknownType);
        }
        if !ty.impls_trait(db, sized, &[]) || !implements_formatting(db, &ty, formatting) {
            break;
        }
        removable = true;
        current = inner;
    }
    Ok(Answer::Holds(removable))
}

pub(crate) fn implements_formatting<'db>(
    db: &'db RootDatabase,
    ty: &ra_ap_hir::Type<'db>,
    formatting: FormattingTrait,
) -> bool {
    let required = match formatting {
        FormattingTrait::Display => "fmt::Display",
        FormattingTrait::Debug => "fmt::Debug",
    };
    Impl::all_for_type(db, ty.strip_references())
        .into_iter()
        .any(|implementation| {
            implementation.trait_ref(db).is_some_and(|trait_ref| {
                builtin_path(db, ModuleDef::Trait(trait_ref.trait_())).as_deref() == Some(required)
                    && ty.impls_trait(db, trait_ref.trait_(), &[])
            })
        })
}

pub(crate) fn display_receiver(
    sema: &Sema<'_>,
    call: &ast::MethodCallExpr,
) -> Result<DisplayReceiver, Reason> {
    let db = sema.db;
    let function = sema.resolve_method_call(call).ok_or(Reason::Unresolved)?;
    if !crate::definition::builtin_trait_method(db, function, "string::ToString") {
        return Ok(DisplayReceiver::Unsupported);
    }
    let receiver = call.receiver().ok_or(Reason::NoNode)?;
    let original = sema
        .type_of_expr(&receiver)
        .ok_or(Reason::UnknownType)?
        .original;
    if original.contains_unknown() {
        return Err(Reason::UnknownType);
    }
    let scope = sema.scope(receiver.syntax()).ok_or(Reason::Unresolved)?;
    let sized =
        Trait::lang(db, scope.krate(), ra_ap_hir::LangItem::Sized).ok_or(Reason::Unresolved)?;
    let mut adjusted = !original.impls_trait(db, sized, &[]);
    let mut target = original;
    // Follow only dereferences selected by method resolution. An arbitrary
    // Deref chain may reach a displayable type unrelated to the call.
    for step in sema.expr_adjustments(&receiver).into_iter().flatten() {
        let Adjust::Deref(overloaded) = step.kind else {
            break;
        };
        adjusted |= overloaded.is_some();
        target = step.target;
    }
    if target.contains_unknown() {
        return Err(Reason::UnknownType);
    }
    if !implements_formatting(db, &target, FormattingTrait::Display) {
        return Ok(DisplayReceiver::Unsupported);
    }
    Ok(if adjusted {
        DisplayReceiver::Adjusted
    } else {
        DisplayReceiver::Direct
    })
}
