//! Resolve local inherent `_unchecked` siblings for a directly written call.
use ra_ap_hir::{
    AsAssocItem, AssocItem, AssocItemContainer, Function, GenericDef, HasVisibility, ModuleDef,
    Semantics,
};
use ra_ap_ide_db::RootDatabase;
use ra_ap_syntax::{SourceFile, ast};
use whippy_evidence::{Answer, Reason, Span};

use crate::{answer::node, extraction::typed_container};

type Sema<'db> = Semantics<'db, RootDatabase>;

fn function(sema: &Sema<'_>, expression: ast::Expr) -> Option<Function> {
    match expression {
        ast::Expr::MethodCallExpr(call) => sema.resolve_method_call(&call),
        ast::Expr::CallExpr(call) => {
            let ast::Expr::PathExpr(path) = call.expr()? else {
                return None;
            };
            match sema.resolve_path(&path.path()?)? {
                ra_ap_hir::PathResolution::Def(ModuleDef::Function(function)) => Some(function),
                _ => None,
            }
        },
        _ => None,
    }
}

fn matching(sema: &Sema<'_>, checked: Function, unchecked: Function) -> bool {
    let db = sema.db;
    let Some(checked_item) = checked.as_assoc_item(db) else {
        return false;
    };
    let Some(unchecked_item) = unchecked.as_assoc_item(db) else {
        return false;
    };
    let (AssocItemContainer::Impl(checked_impl), AssocItemContainer::Impl(unchecked_impl)) =
        (checked_item.container(db), unchecked_item.container(db))
    else {
        return false;
    };
    if checked_impl != unchecked_impl
        || checked_impl.trait_(db).is_some()
        || checked.is_unsafe(db)
        || !unchecked.is_unsafe(db)
        || checked.is_varargs(db) != unchecked.is_varargs(db)
        || !GenericDef::Function(checked).params(db).is_empty()
        || !GenericDef::Function(unchecked).params(db).is_empty()
        || checked_item.visibility(db) != unchecked_item.visibility(db)
    {
        return false;
    }
    let checked_params = checked.assoc_fn_params(db);
    let unchecked_params = unchecked.assoc_fn_params(db);
    if checked_params.len() != unchecked_params.len()
        || !checked_params.iter().zip(&unchecked_params).all(|(left, right)| {
            left.name(db).is_some_and(|name| Some(name) == right.name(db))
                && left.ty() == right.ty()
        })
    {
        return false;
    }
    let checked_return = checked.ret_type(db);
    let Some(container) = typed_container(sema, &checked_return) else {
        return false;
    };
    let Some(unwrapped) = checked_return.type_arguments().next() else {
        return false;
    };
    let unchecked_return = unchecked.ret_type(db);
    matches!(
        container,
        crate::extraction::Container::Option | crate::extraction::Container::Result
    ) && unchecked_return == unwrapped
}

pub fn of(sema: &Sema<'_>, source: &SourceFile, span: Span) -> Result<Answer, Reason> {
    let expression = node::<ast::Expr>(source, span).ok_or(Reason::NoNode)?;
    let checked = function(sema, expression).ok_or(Reason::Unresolved)?;
    let checked_item = checked.as_assoc_item(sema.db).ok_or(Reason::Unresolved)?;
    let AssocItemContainer::Impl(implementation) = checked_item.container(sema.db) else {
        return Ok(Answer::Holds(false));
    };
    if implementation.trait_(sema.db).is_some() {
        return Ok(Answer::Holds(false));
    }
    let sibling_name = format!("{}_unchecked", checked.name(sema.db));
    let sibling = implementation.items(sema.db).into_iter().find_map(|item| match item {
        AssocItem::Function(function) if function.name(sema.db).as_str() == sibling_name => {
            Some(function)
        },
        AssocItem::Function(_) | AssocItem::Const(_) | AssocItem::TypeAlias(_) => None,
    });
    Ok(Answer::Holds(sibling.is_some_and(|unchecked| matching(sema, checked, unchecked))))
}
