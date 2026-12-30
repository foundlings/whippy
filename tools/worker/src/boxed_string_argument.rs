//! Prove a change of generic argument stays valid when a wrapper is boxed as a trait object.
use ra_ap_hir::{Impl, Trait, Type};
use ra_ap_syntax::{
    AstNode, ast,
    ast::{HasGenericParams, HasName, HasTypeBounds},
};
use whippy_evidence::{Definition, Origin, Owner};

use crate::{definition, extraction::Sema, iterator_argument::single_name};

pub(crate) fn bound(
    sema: &Sema<'_>,
    call: &ast::Expr,
    callee: &ast::Fn,
    parameter: &ast::Type,
) -> Option<ast::TypeBound> {
    let name = single_name(parameter)?;
    let generic = name.text();
    let mut params = callee.generic_param_list()?.generic_params();
    let ast::GenericParam::TypeParam(declared) = params.next()? else {
        return None;
    };
    if params.next().is_some()
        || declared.name()?.text() != generic
        || declared.type_bound_list().is_some()
    {
        return None;
    }
    let mut predicates = callee.where_clause()?.predicates();
    let predicate = predicates.next()?;
    let subject = single_name(&predicate.ty()?)?;
    if predicates.next().is_some() || subject.text() != generic || predicate.for_binder().is_some()
    {
        return None;
    }
    let mut bounds = predicate.type_bound_list()?.bounds();
    let bound = bounds.next()?;
    if bounds.next().is_some() {
        return None;
    }
    let output = callee.ret_type()?.ty()?;
    let returned = sole_type_argument(&output)?;
    let returned_generic = single_name(&returned)?;
    if returned_generic.text() != generic {
        return None;
    }
    let independent = callee
        .syntax()
        .children()
        .filter(|node| !ast::BlockExpr::can_cast(node.kind()))
        .flat_map(|node| node.descendants())
        .filter_map(ast::NameRef::cast)
        .filter(|name| name.text() == generic)
        .all(|name| {
            name.syntax() == subject.syntax()
                || name.syntax() == returned_generic.syntax()
                || parameter
                    .syntax()
                    .text_range()
                    .contains_range(name.syntax().text_range())
        });
    if !independent {
        return None;
    }
    let object = returned_box_trait(sema, call)?;
    let result = sema.type_of_expr(call)?.original;
    unconditional_impl(sema, &result, object).then_some(bound)
}

fn returned_box_trait(sema: &Sema<'_>, inner: &ast::Expr) -> Option<Trait> {
    let args = inner.syntax().parent().and_then(ast::ArgList::cast)?;
    let boxed = args.syntax().parent().and_then(ast::CallExpr::cast)?;
    let Definition::Method {
        owner: Owner::Inherent {
            origin: Origin::Builtin,
            path,
        },
        name,
    } = definition::call(sema, &boxed)?
    else {
        return None;
    };
    if path != "boxed::Box" || name != "new" {
        return None;
    }
    let function = boxed.syntax().ancestors().find_map(ast::Fn::cast)?;
    if function.body()?.tail_expr()?.syntax() != boxed.syntax() {
        return None;
    }
    let returned = function.ret_type()?.ty()?;
    let ast::Type::DynTraitType(dynamic) = sole_type_argument(&returned)? else {
        return None;
    };
    let mut bounds = dynamic.type_bound_list()?.bounds();
    let bound = bounds.next()?;
    if bounds.next().is_some() {
        return None;
    }
    let ast::Type::PathType(path) = bound.ty()? else {
        return None;
    };
    let principal = sema.resolve_trait(&path.path()?)?;
    let boxed = sema.type_of_expr(&ast::Expr::CallExpr(boxed))?.adjusted();
    (boxed.type_arguments().next()?.as_dyn_trait() == Some(principal)).then_some(principal)
}

fn unconditional_impl(sema: &Sema<'_>, result: &Type<'_>, object: Trait) -> bool {
    let db = sema.db;
    if !object.direct_supertraits(db).is_empty() || !result.impls_trait(db, object, &[]) {
        return false;
    }
    Impl::all_for_type(db, result.clone())
        .into_iter()
        .any(|implementation| {
            if implementation.trait_(db) != Some(object) {
                return false;
            }
            let Some(written) = sema.source(implementation).map(|source| source.value) else {
                return false;
            };
            unconstrained_receiver(sema, &written, result)
        })
}

fn unconstrained_receiver(sema: &Sema<'_>, implementation: &ast::Impl, result: &Type<'_>) -> bool {
    let Some(mut params) = implementation
        .generic_param_list()
        .map(|list| list.generic_params())
    else {
        return false;
    };
    let Some(ast::GenericParam::TypeParam(parameter)) = params.next() else {
        return false;
    };
    if params.next().is_some()
        || parameter.type_bound_list().is_some()
        || implementation.where_clause().is_some()
    {
        return false;
    }
    let Some(self_type) = implementation.self_ty() else {
        return false;
    };
    let argument = sole_type_argument(&self_type).and_then(|ty| single_name(&ty));
    argument.is_some_and(|name| {
        parameter
            .name()
            .is_some_and(|param| param.text() == name.text())
    }) && sema.resolve_type(&self_type).and_then(|ty| ty.as_adt()) == result.as_adt()
        && result.as_adt().is_some()
}

fn sole_type_argument(ty: &ast::Type) -> Option<ast::Type> {
    use ast::HasGenericArgs;
    let ast::Type::PathType(path) = ty else {
        return None;
    };
    let mut args = path.path()?.segment()?.generic_arg_list()?.generic_args();
    let ast::GenericArg::TypeArg(arg) = args.next()? else {
        return None;
    };
    if args.next().is_some() {
        return None;
    }
    arg.ty()
}
