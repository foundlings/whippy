//! Prove equivalence through a written Default body that solely calls the constructor.
use ra_ap_hir::{AsAssocItem, AssocItem, AssocItemContainer, Function, GenericDef, Impl, ModuleDef};
use ra_ap_syntax::{SourceFile, ast, ast::HasArgList};
use whippy_evidence::{Answer, Reason, Span};

use crate::{
    definition::{builtin_path, builtin_trait_method},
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

fn equivalent(sema: &Sema<'_>, call: &ast::CallExpr) -> Result<bool, Reason> {
    let db = sema.db;
    let function = constructor(sema, call).ok_or(Reason::Unresolved)?;
    let output = sema
        .type_of_expr(&ast::Expr::CallExpr(call.clone()))
        .ok_or(Reason::UnknownType)?
        .original;
    if output.contains_unknown() {
        return Err(Reason::UnknownType);
    }
    if output.as_adt().is_none() {
        return Ok(false);
    }
    if function.name(db).as_str() == "default" && builtin_trait_method(db, function, DEFAULT_TRAIT)
    {
        return Ok(true);
    }
    let Some(item) = function.as_assoc_item(db) else {
        return Ok(false);
    };
    let AssocItemContainer::Impl(owner) = item.container(db) else {
        return Ok(false);
    };
    if owner.trait_(db).is_some() {
        return Ok(false);
    }
    if function.name(db).as_str() == "new"
        && owner.self_ty(db).as_adt().is_some_and(|adt| {
            output.as_adt() == Some(adt)
                && matches!(
                    builtin_path(db, ModuleDef::Adt(adt)).as_deref(),
                    Some(
                        "string::String"
                            | "vec::Vec"
                            | "collections::vec_deque::VecDeque"
                            | "collections::linked_list::LinkedList"
                            | "collections::hash::map::HashMap"
                            | "collections::btree::map::BTreeMap"
                            | "collections::hash::set::HashSet"
                            | "collections::btree::set::BTreeSet"
                            | "collections::binary_heap::BinaryHeap"
                    )
                )
        })
    {
        return Ok(true);
    }
    if !GenericDef::Function(function).params(db).is_empty()
        || function.ret_type(db) != owner.self_ty(db)
    {
        return Ok(false);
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
    let Some((implementation, trait_)) = defaults.next() else {
        return Ok(false);
    };
    if defaults.next().is_some() || !output.impls_trait(db, trait_, &[]) {
        return Ok(false);
    }
    let method = implementation
        .items(db)
        .into_iter()
        .find_map(|item| match item {
            AssocItem::Function(method) if method.name(db).as_str() == "default" => Some(method),
            AssocItem::Function(_) | AssocItem::Const(_) | AssocItem::TypeAlias(_) => None,
        })
        .ok_or(Reason::Unresolved)?;
    written_default_calls(sema, method, function).ok_or(Reason::Unresolved)
}

pub(super) fn of(sema: &Sema<'_>, source: &SourceFile, span: Span) -> Result<Answer, Reason> {
    let call = crate::answer::node::<ast::CallExpr>(source, span).ok_or(Reason::NoNode)?;
    equivalent(sema, &call).map(Answer::Holds)
}
