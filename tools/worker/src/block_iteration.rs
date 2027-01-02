//! Reference trait lookup can omit impls in the referent's declaration block.
use super::Sema;
use ra_ap_hir::{Adt, AssocItem, Function, Impl, ModuleDef, Mutability, PathResolution, Struct, Trait};
use ra_ap_syntax::{
    AstNode,
    ast::{self, HasGenericParams},
};
use whippy_evidence::Reason;

pub(super) fn matches(
    sema: &Sema<'_>,
    structure: Struct,
    function: Function,
    standard: Trait,
    wanted: Mutability,
) -> Result<bool, Reason> {
    let db = sema.db;
    let declared = sema.source(structure).ok_or(Reason::Unresolved)?;
    if declared.file_id.is_macro() || declared.value.generic_param_list().is_some() {
        return Ok(false);
    }
    let mut selected = None;
    for implementation in Impl::all_in_module(db, structure.module(db)) {
        let ty = implementation.self_ty(db);
        let Some((inner, kind)) = ty.as_reference() else {
            continue;
        };
        if kind != wanted
            || inner.as_adt() != Some(Adt::Struct(structure))
            || implementation.trait_(db) != Some(standard)
        {
            continue;
        }
        let source = sema.source(implementation).ok_or(Reason::Unresolved)?;
        if source.file_id.is_macro()
            || implementation.is_negative(db)
            || source.value.where_clause().is_some()
            || source.value.generic_param_list().is_some_and(|params| {
                params
                    .generic_params()
                    .any(|p| !matches!(p, ast::GenericParam::LifetimeParam(_)))
            })
        {
            return Ok(false);
        }
        let alias = implementation
            .items(db)
            .into_iter()
            .find_map(|item| match item {
                AssocItem::TypeAlias(alias) if alias.name(db).as_str() == "IntoIter" => Some(alias),
                _ => None,
            })
            .ok_or(Reason::Unresolved)?;
        let Some(ast::Type::RefType(reference)) = source.value.self_ty() else {
            return Ok(false);
        };
        let lifetime = reference
            .lifetime()
            .map(|lt| lt.syntax().text().to_string());
        if lifetime.as_deref() == Some("'static") {
            return Ok(false);
        }
        if selected.replace((alias, lifetime)).is_some() {
            return Err(Reason::Unresolved);
        }
    }
    let Some((alias, lifetime)) = selected else {
        return Ok(false);
    };
    let method = sema.source(function).ok_or(Reason::Unresolved)?;
    if method.file_id.is_macro() || method.value.generic_param_list().is_some() {
        return Ok(false);
    }
    let output = method
        .value
        .ret_type()
        .and_then(|ret| ret.ty())
        .ok_or(Reason::Unresolved)?;
    // An explicit projection names exactly the selected borrowed implementation.
    let ast::Type::PathType(output) = output else {
        return Ok(false);
    };
    let path = output.path().ok_or(Reason::Unresolved)?;
    if let Some(anchor) = path
        .qualifier()
        .and_then(|q| q.segment())
        .and_then(|segment| segment.type_anchor())
    {
        let Some(ast::Type::RefType(reference)) = anchor.self_ty() else {
            return Ok(false);
        };
        let Some(ast::Type::PathType(subject)) = reference.ty() else {
            return Ok(false);
        };
        let trait_path = anchor
            .trait_()
            .and_then(|ty| ty.path())
            .ok_or(Reason::Unresolved)?;
        return Ok(path
            .segment()
            .and_then(|segment| segment.name_ref())
            .is_some_and(|name| name.text() == "IntoIter")
            && reference.mut_token().is_some() == (wanted == Mutability::Mut)
            && reference
                .lifetime()
                .is_none_or(|lt| lt.syntax().text() == "'_")
            && subject.syntax().text() == "Self"
            && matches!(sema.resolve_path(&trait_path),Some(PathResolution::Def(ModuleDef::Trait(t))) if t == standard));
    }
    // For explicit slice iterators the output lifetime must follow the borrow.
    let Some(lifetime) = lifetime else {
        return Ok(false);
    };
    let written = sema
        .source(alias)
        .ok_or(Reason::Unresolved)?
        .value
        .ty()
        .ok_or(Reason::Unresolved)?;
    if !written
        .syntax()
        .descendants()
        .filter_map(ast::Lifetime::cast)
        .map(|lt| lt.syntax().text().to_string())
        .eq([lifetime])
        || !output
            .syntax()
            .descendants()
            .filter_map(ast::Lifetime::cast)
            .map(|lt| lt.syntax().text().to_string())
            .eq(["'_"])
    {
        return Ok(false);
    }
    let expected = alias.ty(db);
    let actual = function.ret_type(db);
    let path = match wanted {
        Mutability::Shared => "slice::iter::Iter",
        Mutability::Mut => "slice::iter::IterMut",
    };
    if !crate::iterator_maps::canonical_type(sema, &expected, path)
        || expected.as_adt() != actual.as_adt()
    {
        return Ok(false);
    }
    let element = expected
        .type_arguments()
        .next()
        .and_then(|ty| ty.as_builtin());
    Ok(element.is_some()
        && element
            == actual
                .type_arguments()
                .next()
                .and_then(|ty| ty.as_builtin()))
}
