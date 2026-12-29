//! Prove equivalence through a written Default body that solely calls the constructor.
use ra_ap_hir::{AsAssocItem, AssocItem, AssocItemContainer, Function, GenericDef, Impl, ModuleDef};
use ra_ap_syntax::{SourceFile, ast, ast::HasArgList};
use whippy_evidence::{Answer, Reason, Span};

use crate::{
    definition::builtin_trait_method,
    extraction::{Sema, ungroup},
};

const DEFAULT_TRAIT: &str = "default::Default";

fn constructor(sema: &Sema<'_>, call: &ast::CallExpr) -> Option<Function> {
    if call.arg_list()?.args().next().is_some() {
        return None;
    }
    let ast::Expr::PathExpr(path) = call.expr().and_then(ungroup)? else {
        return None;
    };
    let ra_ap_hir::PathResolution::Def(ModuleDef::Function(function)) =
        sema.resolve_path(&path.path()?)?
    else {
        return None;
    };
    Some(function)
}

fn written_default_calls(sema: &Sema<'_>, default: Function, expected: Function) -> Option<bool> {
    let source = sema.source(default)?;
    if source.file_id.is_macro() {
        return Some(false);
    }
    let body = source.value.body()?.stmt_list()?;
    if body.statements().next().is_some() {
        return Some(false);
    }
    let ast::Expr::CallExpr(call) = ungroup(body.tail_expr()?)? else {
        return Some(false);
    };
    if constructor(sema, &call)? != expected {
        return Some(false);
    }
    // The replacement constructor returns its inherent impl's self type and
    // has no own generic parameters. Matching the body call's output to the
    // Default signature also pins the constructor's impl substitutions.
    let output = sema.type_of_expr(&ast::Expr::CallExpr(call))?.original;
    Some(!output.contains_unknown() && output == default.ret_type(sema.db))
}

fn equivalent(sema: &Sema<'_>, call: &ast::CallExpr) -> Option<bool> {
    let db = sema.db;
    let function = constructor(sema, call)?;
    if function.name(db).as_str() == "default" && builtin_trait_method(db, function, DEFAULT_TRAIT)
    {
        return Some(true);
    }
    let AssocItemContainer::Impl(owner) = function.as_assoc_item(db)?.container(db) else {
        return Some(false);
    };
    if owner.trait_(db).is_some()
        || !GenericDef::Function(function).params(db).is_empty()
        || function.ret_type(db) != owner.self_ty(db)
    {
        return Some(false);
    }
    let output = sema
        .type_of_expr(&ast::Expr::CallExpr(call.clone()))?
        .original;
    if output.contains_unknown() || output.as_adt().is_none() {
        return None;
    }
    let mut defaults = Impl::all_for_type(db, output.clone())
        .into_iter()
        .filter_map(|item| {
            let trait_ = item.trait_(db)?;
            let krate = trait_.module(db).krate(db);
            if !krate.is_builtin(db)
                || ModuleDef::Trait(trait_)
                    .canonical_path(db, krate.edition(db))
                    .as_deref()
                    != Some(DEFAULT_TRAIT)
            {
                return None;
            }
            Some((item, trait_))
        });
    let (implementation, trait_) = defaults.next()?;
    if defaults.next().is_some() || !output.impls_trait(db, trait_, &[]) {
        return Some(false);
    }
    let method = implementation
        .items(db)
        .into_iter()
        .find_map(|item| match item {
            AssocItem::Function(method) if method.name(db).as_str() == "default" => Some(method),
            AssocItem::Function(_) | AssocItem::Const(_) | AssocItem::TypeAlias(_) => None,
        })?;
    written_default_calls(sema, method, function)
}

pub(super) fn of(sema: &Sema<'_>, source: &SourceFile, span: Span) -> Result<Answer, Reason> {
    let call = crate::answer::node::<ast::CallExpr>(source, span).ok_or(Reason::NoNode)?;
    equivalent(sema, &call)
        .map(Answer::Holds)
        .ok_or(Reason::Unresolved)
}
