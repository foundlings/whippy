//! Check the extra obligation after substituting the pre-conversion receiver.
use crate::iterator_argument::{single_name, standard_bound};
use ra_ap_hir::{AsAssocItem, Function, Semantics, Trait, Type};
use ra_ap_ide_db::RootDatabase;
use ra_ap_syntax::{
    AstNode,
    ast::{self, HasGenericArgs, HasGenericParams, HasName, HasTypeBounds},
};

type Sema<'db> = Semantics<'db, RootDatabase>;

fn unary(sema: &Sema<'_>, bound: &ast::TypeBound) -> Option<(Trait, ast::Type)> {
    if bound.for_binder().is_some()
        || bound.question_mark_token().is_some()
        || bound.const_token().is_some()
        || bound.tilde_token().is_some()
        || bound.async_token().is_some()
    {
        return None;
    }
    let ast::Type::PathType(ty) = bound.ty()? else {
        return None;
    };
    let path = ty.path()?;
    let item = sema.resolve_trait(&path)?;
    let mut params = sema
        .source(item)?
        .value
        .generic_param_list()?
        .generic_params();
    if !matches!(params.next()?, ast::GenericParam::TypeParam(_)) || params.next().is_some() {
        return None;
    }
    let mut args = path.segment()?.generic_arg_list()?.generic_args();
    let ast::GenericArg::TypeArg(arg) = args.next()? else {
        return None;
    };
    if args.next().is_some() {
        return None;
    }
    Some((item, arg.ty()?))
}

fn only_type(arg: ast::GenericArg) -> Option<ast::Type> {
    let ast::GenericArg::TypeArg(value) = arg else {
        return None;
    };
    value.ty()
}

pub fn proven<'db>(
    sema: &Sema<'db>,
    function: Function,
    written: &ast::Fn,
    explicit: Option<&ast::GenericArgList>,
    replacement: &Type<'db>,
) -> bool {
    check(sema, function, written, explicit, replacement) == Some(true)
}

fn check<'db>(
    sema: &Sema<'db>,
    function: Function,
    written: &ast::Fn,
    explicit: Option<&ast::GenericArgList>,
    replacement: &Type<'db>,
) -> Option<bool> {
    if function.as_assoc_item(sema.db).is_some()
        || written.ret_type().is_some()
        || written.param_list()?.params().count() != 1
        || !replacement.generic_params(sema.db).is_empty()
    {
        return None;
    }
    let input = single_name(&written.param_list()?.params().next()?.ty()?)?;
    // A bound on a different parameter can still mention the iterator.
    // Its substitution would introduce another obligation we have not proved.
    let generics = written.generic_param_list()?;
    if generics
        .syntax()
        .descendants()
        .filter_map(ast::NameRef::cast)
        .any(|name| name.text() == input.text())
    {
        return None;
    }
    let mut params = generics.generic_params();
    let first = params.next()?;
    let (iter, substitution) = if let Some(list) = explicit {
        let ast::GenericParam::TypeParam(other) = first else {
            return None;
        };
        let mut args = list.generic_args();
        let concrete = sema.resolve_type(&only_type(args.next()?)?)?;
        if concrete.contains_unknown()
            || !concrete.generic_params(sema.db).is_empty()
            || !matches!(only_type(args.next()?)?, ast::Type::InferType(_))
            || args.next().is_some()
        {
            return None;
        }
        (params.next()?, Some((other.name()?, concrete)))
    } else {
        (first, None)
    };
    let ast::GenericParam::TypeParam(iter) = iter else {
        return None;
    };
    if params.next().is_some()
        || iter.name()?.text() != input.text()
        || iter.type_bound_list().is_some()
    {
        return None;
    }
    let mut predicates = written.where_clause()?.predicates();
    let predicate = predicates.next()?;
    if predicate.for_binder().is_some() || single_name(&predicate.ty()?)?.text() != input.text() {
        return None;
    }
    let mut bounds = predicate.type_bound_list()?.bounds();
    let standard = bounds.next()?;
    standard_bound(sema, function, &standard)?;
    if standard
        .syntax()
        .descendants()
        .filter_map(ast::NameRef::cast)
        .any(|name| name.text() == input.text())
    {
        return None;
    }
    // Both sides must have the same type owner before calling impls_trait.
    // The signature and the call normally belong to different bodies.
    let db = sema.db;
    if let Some((name, concrete)) = substitution {
        let (helper, arg) = unary(sema, &bounds.next()?)?;
        if single_name(&arg)?.text() != name.text()
            || bounds.next().is_some()
            || predicates.next().is_some()
        {
            return None;
        }
        let concrete = concrete.try_rebase_into(db, replacement)?;
        Some(replacement.impls_trait(db, helper, &[concrete]))
    } else {
        let reverse = predicates.next()?;
        if bounds.next().is_some() || predicates.next().is_some() || reverse.for_binder().is_some()
        {
            return None;
        }
        let subject = sema.resolve_type(&reverse.ty()?)?;
        let mut requirements = reverse.type_bound_list()?.bounds();
        let (helper, arg) = unary(sema, &requirements.next()?)?;
        if subject.as_builtin().is_none()
            || requirements.next().is_some()
            || single_name(&arg)?.text() != input.text()
        {
            return None;
        }
        let subject = subject.try_rebase_into(db, replacement)?;
        Some(subject.impls_trait(db, helper, std::slice::from_ref(replacement)))
    }
}
