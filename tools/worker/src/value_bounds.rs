//! Determine when callers can already lend a generic argument.
use ra_ap_hir::{GenericDef, LangItem, ModuleDef, Mutability, Semantics, Trait, Type};
use ra_ap_ide_db::RootDatabase;
use ra_ap_syntax::{
    AstNode,
    ast::{self, HasGenericArgs, HasGenericParams, HasTypeBounds},
};
use whippy_evidence::Reason;

type Sema<'db> = Semantics<'db, RootDatabase>;

struct Requirement<'db> {
    item: Trait,
    argument: Option<Type<'db>>,
}

fn requirement<'db>(sema: &Sema<'db>, bound: &ast::TypeBound) -> Option<Requirement<'db>> {
    if bound.for_binder().is_some() || bound.question_mark_token().is_some() {
        return None;
    }
    let ast::Type::PathType(path) = bound.ty()? else {
        return None;
    };
    let path = path.path()?;
    let item = sema.resolve_trait(&path)?;
    let db = sema.db;
    let krate = item.module(db).krate(db);
    if krate.is_builtin(db)
        && matches!(
            ModuleDef::Trait(item)
                .canonical_path(db, krate.edition(db))
                .as_deref(),
            Some("borrow::Borrow" | "ops::range::RangeBounds")
        )
    {
        return None;
    }
    let segment = path.segment()?;
    if item.is_auto(db) || segment.parenthesized_arg_list().is_some() {
        return None;
    }
    let lifetimes = GenericDef::Trait(item).lifetime_params(db).len();
    let Some(list) = segment.generic_arg_list() else {
        return (lifetimes == 0 && item.type_or_const_param_count(db, false) == 0).then_some(
            Requirement {
                item,
                argument: None,
            },
        );
    };
    let mut arguments = list.generic_args();
    let mut params = sema
        .source(item)?
        .value
        .generic_param_list()?
        .generic_params();
    if lifetimes == 1 {
        if !matches!(params.next()?, ast::GenericParam::LifetimeParam(_))
            || !matches!(arguments.next()?, ast::GenericArg::LifetimeArg(_))
        {
            return None;
        }
    } else if lifetimes != 0 {
        return None;
    }
    let ast::GenericArg::TypeArg(argument) = arguments.next()? else {
        return None;
    };
    if !matches!(params.next()?, ast::GenericParam::TypeParam(_))
        || params.next().is_some()
        || arguments.next().is_some()
    {
        return None;
    }
    let concrete = sema.resolve_type(&argument.ty()?)?;
    if !concrete.is_unit() && concrete.as_builtin().is_none() {
        return None;
    }
    Some(Requirement {
        item,
        argument: Some(concrete),
    })
}

pub fn exempt<'db>(
    sema: &Sema<'db>,
    ty: &Type<'db>,
    binding: &ast::IdentPat,
) -> Result<bool, Reason> {
    let db = sema.db;
    let Some(parameter) = ty.as_type_param(db) else {
        return Ok(ty.as_impl_traits(db).is_some());
    };
    let written = binding
        .syntax()
        .parent()
        .and_then(ast::Param::cast)
        .and_then(|param| param.ty());
    let bounds = if let Some(ast::Type::ImplTraitType(opaque)) = written {
        opaque.type_bound_list()
    } else if let Some(ast::TypeOrConstParam::Type(named)) = sema
        .source(parameter.merge())
        .and_then(|source| source.value.left())
    {
        named.type_bound_list()
    } else {
        return Ok(true);
    };
    let sized = Trait::lang(db, parameter.module(db).krate(db), LangItem::Sized)
        .ok_or(Reason::Unresolved)?;
    let mut requirements = Vec::new();
    for bound in bounds.into_iter().flat_map(|list| list.bounds()) {
        let Some(required) = requirement(sema, &bound) else {
            return Ok(true);
        };
        if required.item != sized {
            requirements.push(required);
        }
    }
    if parameter
        .trait_bounds(db)
        .iter()
        .any(|item| *item != sized && !requirements.iter().any(|required| required.item == *item))
    {
        return Ok(true);
    }
    if requirements.is_empty() {
        return Ok(false);
    }
    let reference = ty.add_reference(db, Mutability::Shared);
    Ok(requirements
        .into_iter()
        .all(|required| reference.impls_trait(db, required.item, required.argument.as_slice())))
}
