//! Trait and Sized evidence for redundant references in formatting arguments.
use ra_ap_hir::{Impl, ModuleDef, Semantics, Trait};
use ra_ap_ide_db::RootDatabase;
use ra_ap_syntax::{AstNode, SourceFile, ast};
use whippy_evidence::{Answer, FormattingTrait, Reason, Span};

use crate::{answer::node, definition::builtin_path};

type Sema<'db> = Semantics<'db, RootDatabase>;

pub fn answer(
    sema: &Sema<'_>,
    source: &SourceFile,
    span: Span,
    formatting: FormattingTrait,
) -> Result<Answer, Reason> {
    let expression = node::<ast::Expr>(source, span).ok_or(Reason::NoNode)?;
    let function_syntax = expression
        .syntax()
        .ancestors()
        .find_map(ast::Fn::cast)
        .ok_or(Reason::NoNode)?;
    let function = sema.to_def(&function_syntax).ok_or(Reason::Unresolved)?;
    let db = sema.db;
    let sized = Trait::lang(
        db,
        function.module(db).krate(db),
        ra_ap_hir::LangItem::Sized,
    )
    .ok_or(Reason::Unresolved)?;
    let mut current = expression;
    let mut removable = false;
    loop {
        let ast::Expr::RefExpr(reference) = &current else {
            break;
        };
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
        if !ty.impls_trait(db, sized, &[]) || !implements_formatting(db, ty, formatting) {
            break;
        }
        removable = true;
        current = inner;
    }
    Ok(Answer::Holds(removable))
}

fn implements_formatting(
    db: &RootDatabase,
    ty: ra_ap_hir::Type<'_>,
    formatting: FormattingTrait,
) -> bool {
    let required = match formatting {
        FormattingTrait::Display => "fmt::Display",
        FormattingTrait::Debug => "fmt::Debug",
    };
    Impl::all_for_type(db, ty)
        .into_iter()
        .any(|implementation| {
            implementation.trait_ref(db).is_some_and(|trait_ref| {
                builtin_path(db, ModuleDef::Trait(trait_ref.trait_())).as_deref() == Some(required)
            })
        })
}
