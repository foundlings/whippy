//! The written generic parameter that receives an explicit iterator conversion.
use ra_ap_hir::{
    Adjust, AutoBorrow, Function, HirFileId, LangItem, ModuleDef, PathResolution, Semantics, Trait,
    Type,
};
use ra_ap_ide_db::RootDatabase;
use ra_ap_syntax::{
    AstNode, ast,
    ast::{HasGenericArgs, HasGenericParams, HasName, HasTypeBounds},
};
use whippy_evidence::Reason;

type Sema<'db> = Semantics<'db, RootDatabase>;

fn receiving_parameter(
    sema: &Sema<'_>,
    call: &ast::MethodCallExpr,
) -> Option<(Function, usize, Option<ast::GenericArgList>)> {
    let mut argument = call.syntax().clone();
    while let Some(parent) = argument
        .parent()
        .filter(|node| ast::ParenExpr::can_cast(node.kind()))
    {
        argument = parent;
    }
    let list = ast::ArgList::cast(argument.parent()?)?;
    let index = list.args().position(|item| *item.syntax() == argument)?;
    let parent = ast::Expr::cast(list.syntax().parent()?)?;
    if let ast::Expr::MethodCallExpr(method) = parent {
        if method.generic_arg_list().is_some() {
            return None;
        }
        let function = sema.resolve_method_call(&method)?;
        let index = index.checked_add(usize::from(function.self_param(sema.db).is_some()))?;
        return Some((function, index, None));
    }
    let ast::Expr::CallExpr(function) = parent else {
        return None;
    };
    let ast::Expr::PathExpr(callee) = function.expr()? else {
        return None;
    };
    let path = callee.path()?;
    if path.qualifier().is_some_and(|q| {
        q.syntax()
            .descendants()
            .any(|node| ast::GenericArgList::can_cast(node.kind()))
    }) {
        return None;
    }
    let PathResolution::Def(ModuleDef::Function(function)) = sema.resolve_path(&path)? else {
        return None;
    };
    Some((function, index, path.segment()?.generic_arg_list()))
}

pub(super) fn single_name(ty: &ast::Type) -> Option<ast::NameRef> {
    let ast::Type::PathType(ty) = ty else {
        return None;
    };
    let path = ty.path()?;
    if path.qualifier().is_some() || path.coloncolon_token().is_some() {
        return None;
    }
    let segment = path.segment()?;
    if segment.generic_arg_list().is_some() {
        return None;
    }
    segment.name_ref()
}

pub(crate) fn named_bound(
    function: &ast::Fn,
    ty: &ast::Type,
    returned: Option<&ast::NameRef>,
) -> Option<ast::TypeBound> {
    let parameter = single_name(ty)?;
    let generics = function.generic_param_list()?;
    let named = generics.generic_params().find_map(|generic| {
        let ast::GenericParam::TypeParam(generic) = generic else {
            return None;
        };
        (generic.name()?.text() == parameter.text()).then_some(generic)
    })?;

    let mut allowed = vec![parameter.syntax().clone()];
    if let Some(returned) = returned {
        allowed.push(returned.syntax().clone());
    }
    let mut bounds: Vec<_> = named
        .type_bound_list()
        .into_iter()
        .flat_map(|list| list.bounds())
        .collect();
    for predicate in function
        .where_clause()
        .into_iter()
        .flat_map(|clause| clause.predicates())
    {
        if let Some(name) = predicate.ty().as_ref().and_then(single_name)
            && name.text() == parameter.text()
        {
            if predicate.for_binder().is_some() {
                return None;
            }
            allowed.push(name.syntax().clone());
            bounds.extend(predicate.type_bound_list()?.bounds());
        }
    }
    let signature = function
        .syntax()
        .children()
        .filter(|node| !ast::BlockExpr::can_cast(node.kind()));
    if signature
        .flat_map(|node| node.descendants())
        .filter_map(ast::NameRef::cast)
        .any(|name| name.text() == parameter.text() && !allowed.contains(name.syntax()))
    {
        return None;
    }
    if bounds.len() != 1 {
        return None;
    }
    bounds.pop()
}

fn into_iter_bound(
    sema: &Sema<'_>,
    function: Function,
    ty: ast::Type,
    written: &ast::Fn,
) -> Option<()> {
    let bound = if let ast::Type::ImplTraitType(opaque) = ty {
        let mut bounds = opaque.type_bound_list()?.bounds();
        let bound = bounds.next()?;
        if bounds.next().is_some() {
            return None;
        }
        bound
    } else {
        named_bound(written, &ty, None)?
    };
    standard_bound(sema, function, &bound)
}

pub(super) fn standard_bound(
    sema: &Sema<'_>,
    function: Function,
    bound: &ast::TypeBound,
) -> Option<()> {
    if bound.for_binder().is_some()
        || bound.question_mark_token().is_some()
        || bound.const_token().is_some()
        || bound.tilde_token().is_some()
        || bound.async_token().is_some()
    {
        return None;
    }
    let ast::Type::PathType(trait_type) = bound.ty()? else {
        return None;
    };
    let path = trait_type.path()?;
    let PathResolution::Def(ModuleDef::Trait(resolved)) = sema.resolve_path(&path)? else {
        return None;
    };
    let db = sema.db;
    if Trait::lang(db, function.module(db).krate(db), LangItem::IntoIterator)? != resolved {
        return None;
    }
    if let Some(generics) = path.segment()?.generic_arg_list() {
        let mut args = generics.generic_args();
        let ast::GenericArg::AssocTypeArg(item) = args.next()? else {
            return None;
        };
        if item.name_ref()?.text() != "Item"
            || item.eq_token().is_none()
            || item.ty().is_none()
            || args.next().is_some()
        {
            return None;
        }
    }
    Some(())
}

pub fn accepts_receiver<'db>(
    sema: &Sema<'db>,
    call: &ast::MethodCallExpr,
    receiver: &ast::Expr,
    iterator_type: &Type<'db>,
) -> Result<bool, Reason> {
    let Some((function, index, explicit)) = receiving_parameter(sema, call) else {
        return Ok(false);
    };
    let source = sema.source(function).ok_or(Reason::NoNode)?;
    if !matches!(source.file_id, HirFileId::FileId(_)) {
        return Ok(false);
    }
    let Some(ty) = source
        .value
        .param_list()
        .and_then(|list| list.params().nth(index))
        .and_then(|parameter| parameter.ty())
    else {
        return Ok(false);
    };
    let simple = explicit.is_none() && into_iter_bound(sema, function, ty, &source.value).is_some();
    let info = sema.type_of_expr(receiver).ok_or(Reason::UnknownType)?;
    let effective = if let Some(adjusted) = info.adjusted {
        let steps = sema.expr_adjustments(receiver).ok_or(Reason::UnknownType)?;
        let derefs = match steps.split_last() {
            Some((last, before)) if matches!(last.kind, Adjust::Borrow(AutoBorrow::Ref(_))) => {
                before
            },
            _ if adjusted.is_copy(sema.db) => steps.as_slice(),
            _ => return Ok(false),
        };
        if adjusted.contains_unknown()
            || !derefs
                .iter()
                .all(|step| matches!(step.kind, Adjust::Deref(_)))
        {
            return Ok(false);
        }
        adjusted
    } else {
        info.original
    };
    if !simple
        && !crate::iterator_obligation::proven(
            sema,
            function,
            &source.value,
            explicit.as_ref(),
            &effective,
        )
    {
        return Ok(false);
    }
    // Preserve the actual receiver adjustments. Passing this type to the
    // consumer selects the same IntoIter and therefore the same Item.
    Ok(effective
        .into_iterator_iter(sema.db)
        .is_some_and(|direct| direct == *iterator_type && !direct.contains_unknown()))
}

pub fn accepts_argument(sema: &Sema<'_>, argument: &ast::MethodCallExpr) -> Result<bool, Reason> {
    let Some((function, index, explicit)) = receiving_parameter(sema, argument) else {
        return Ok(false);
    };
    if explicit.is_some() {
        return Ok(false);
    }
    let source = sema.source(function).ok_or(Reason::NoNode)?;
    if !matches!(source.file_id, HirFileId::FileId(_)) {
        return Ok(false);
    }
    let Some(parameter) = source
        .value
        .param_list()
        .and_then(|list| list.params().nth(index))
        .and_then(|parameter| parameter.ty())
    else {
        return Ok(false);
    };
    Ok(into_iter_bound(sema, function, parameter, &source.value).is_some())
}
