//! Verify one fixed input and one higher-ranked borrow on both sides of a callback.
use ra_ap_hir::{AsAssocItem, LangItem, ModuleDef, PathResolution, Semantics, Trait};
use ra_ap_ide_db::RootDatabase;
use ra_ap_syntax::{
    AstNode, ast,
    ast::{HasGenericParams, HasTypeBounds},
};
use whippy_evidence::Reason;

type Sema<'db> = Semantics<'db, RootDatabase>;

#[derive(PartialEq, Eq)]
enum Fixed {
    First,
    Second,
}

fn pair<T>(mut items: impl Iterator<Item = T>) -> Option<(T, T)> {
    let pair = (items.next()?, items.next()?);
    items.next().is_none().then_some(pair)
}

fn elided(ty: &ast::Type) -> bool {
    matches!(ty, ast::Type::RefType(reference)
        if reference.lifetime().is_none() && reference.mut_token().is_none())
}

// An explicit type outlives bound makes the named lifetime early-bound.
fn callee_input(sema: &Sema<'_>, declaration: &ast::Fn) -> Option<Fixed> {
    if declaration.where_clause().is_some() {
        return None;
    }
    let (ast::GenericParam::LifetimeParam(region), ast::GenericParam::TypeParam(ty)) =
        pair(declaration.generic_param_list()?.generic_params())?
    else {
        return None;
    };
    let lifetime = sema.to_def(&region)?;
    let mut bounds = ty.type_bound_list()?.bounds();
    if sema.resolve_lifetime_param(&bounds.next()?.lifetime()?)? != lifetime
        || bounds.next().is_some()
    {
        return None;
    }
    let (first, second) = pair(declaration.param_list()?.params())?;
    let (fixed, position) = match (first.ty()?, second.ty()?) {
        (ast::Type::RefType(named), other) if elided(&other) => (named, Fixed::First),
        (other, ast::Type::RefType(named)) if elided(&other) => (named, Fixed::Second),
        _ => return None,
    };
    (sema.resolve_lifetime_param(&fixed.lifetime()?)? == lifetime
        && sema.resolve_type(&fixed.ty()?)?.as_type_param(sema.db)? == sema.to_def(&ty)?)
    .then_some(position)
}

// The consumer fixes the first or second callback argument through a separate
// value parameter. Two elided borrows instead require two universal lifetimes.
fn consumer_input(sema: &Sema<'_>, declaration: &ast::Fn) -> Option<Fixed> {
    let db = sema.db;
    let (first, second) = pair(declaration.param_list()?.params())?;
    let (value, callback) = match (first.ty()?, second.ty()?) {
        (ast::Type::ImplTraitType(bound), value) | (value, ast::Type::ImplTraitType(bound)) => {
            (value, bound)
        },
        _ => return None,
    };
    let parameter = sema.resolve_type(&value)?.as_type_param(db)?;
    let mut bounds = callback.type_bound_list()?.bounds();
    let bound = bounds.next()?;
    if bounds.next().is_some() || bound.for_binder().is_some() {
        return None;
    }
    let ast::Type::PathType(ty) = bound.ty()? else {
        return None;
    };
    let path = ty.path()?;
    let PathResolution::Def(ModuleDef::Trait(required)) = sema.resolve_path(&path)? else {
        return None;
    };
    if Trait::lang(db, parameter.module(db).krate(db), LangItem::Fn)? != required {
        return None;
    }
    let (a, b) = pair(path.segment()?.parenthesized_arg_list()?.type_args())?;
    match (a.ty()?, b.ty()?) {
        (value, other)
            if elided(&other) && sema.resolve_type(&value)?.as_type_param(db)? == parameter =>
        {
            Some(Fixed::First)
        },
        (other, value)
            if elided(&other) && sema.resolve_type(&value)?.as_type_param(db)? == parameter =>
        {
            Some(Fixed::Second)
        },
        _ => None,
    }
}

pub fn mixed_inputs(
    sema: &Sema<'_>,
    target: &ast::Fn,
    wrapper: &ast::ClosureExpr,
) -> Result<bool, Reason> {
    let Some(fixed) = callee_input(sema, target) else {
        return Ok(false);
    };
    let Some(ast::Expr::PathExpr(caller)) = wrapper
        .syntax()
        .parent()
        .and_then(ast::ArgList::cast)
        .and_then(|args| args.syntax().parent())
        .and_then(ast::CallExpr::cast)
        .and_then(|call| call.expr())
    else {
        return Ok(false);
    };
    let Some(PathResolution::Def(ModuleDef::Function(function))) =
        sema.resolve_path(&caller.path().ok_or(Reason::NoNode)?)
    else {
        return Ok(false);
    };
    if function.as_assoc_item(sema.db).is_some() {
        return Ok(false);
    }
    let Some(declaration) = crate::forwarding::safe_function(sema, function)? else {
        return Ok(false);
    };
    Ok(consumer_input(sema, &declaration) == Some(fixed))
}
