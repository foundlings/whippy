//! Canonical identities and layout of directly written types.
use ra_ap_hir::{LangItem, ModuleDef, PathResolution, Semantics, Trait};
use ra_ap_ide_db::RootDatabase;
use ra_ap_syntax::{AstNode, SourceFile, ast};
use whippy_evidence::{Answer, Reason, Span};

use crate::answer::node;

pub fn builtin_type_path(
    sema: &Semantics<'_, RootDatabase>,
    source: &SourceFile,
    span: Span,
) -> Result<Answer, Reason> {
    let path = node::<ast::Path>(source, span).ok_or(Reason::NoNode)?;
    let definition = sema.resolve_path(&path).ok_or(Reason::Unresolved)?;
    // Recent core releases expose atomic integer types through aliases.
    // Keep the written standard identity and reject user aliases.
    let PathResolution::Def(item @ (ModuleDef::Adt(_) | ModuleDef::TypeAlias(_))) = definition
    else {
        return Ok(Answer::Listed(None));
    };
    Ok(Answer::Listed(crate::definition::builtin_path(
        sema.db, item,
    )))
}

pub fn borrowed_payload(
    sema: &Semantics<'_, RootDatabase>,
    source: &SourceFile,
    span: Span,
) -> Result<Answer, Reason> {
    let written = node::<ast::Type>(source, span).ok_or(Reason::NoNode)?;
    if !matches!(written, ast::Type::DynTraitType(_)) {
        return Ok(Answer::Holds(true));
    }
    let ty = sema.resolve_type(&written).ok_or(Reason::UnknownType)?;
    if ty.is_unknown() {
        return Err(Reason::UnknownType);
    }
    let binding = ty.as_dyn_trait().is_some_and(|principal| {
        crate::definition::builtin_path(sema.db, ModuleDef::Trait(principal)).as_deref()
            == Some("any::Any")
    });
    Ok(Answer::Holds(!binding))
}

pub fn sized(
    sema: &Semantics<'_, RootDatabase>,
    source: &SourceFile,
    span: Span,
) -> Result<Answer, Reason> {
    let written = node::<ast::Type>(source, span).ok_or(Reason::NoNode)?;
    let ty = sema.resolve_type(&written).ok_or(Reason::UnknownType)?;
    if ty.contains_unknown() {
        return Err(Reason::UnknownType);
    }
    let krate = sema
        .scope(written.syntax())
        .ok_or(Reason::Unresolved)?
        .krate();
    let sized = Trait::lang(sema.db, krate, LangItem::Sized).ok_or(Reason::Unresolved)?;
    Ok(Answer::Holds(ty.impls_trait(sema.db, sized, &[])))
}

pub fn smaller_than(
    sema: &Semantics<'_, RootDatabase>,
    source: &SourceFile,
    span: Span,
    bytes: u64,
) -> Result<Answer, Reason> {
    let written = node::<ast::Type>(source, span).ok_or(Reason::NoNode)?;
    let db = sema.db;
    let ty = sema
        .resolve_type(&written)
        .filter(|ty| !ty.is_unknown())
        .or_else(|| {
            // Some declaration signatures have name resolution without type inference.
            let ast::Type::PathType(path) = &written else {
                return None;
            };
            let PathResolution::Def(ModuleDef::BuiltinType(primitive)) =
                sema.resolve_path(&path.path()?)?
            else {
                return None;
            };
            Some(primitive.ty(db))
        })
        .ok_or(Reason::UnknownType)?;
    if ty.contains_unknown() || !ty.generic_params(db).is_empty() {
        return Ok(Answer::Holds(false));
    }
    let krate = sema
        .scope(written.syntax())
        .ok_or(Reason::Unresolved)?
        .krate();
    let sized = Trait::lang(db, krate, LangItem::Sized).ok_or(Reason::Unresolved)?;
    if !ty.impls_trait(db, sized, &[]) {
        return Ok(Answer::Holds(false));
    }
    // The worker protocol represents every layout failure as unavailable evidence.
    let layout = ty
        .layout(db)
        .map_err(|_layout_error| Reason::UnknownLayout)?;
    Ok(Answer::Holds(layout.size() < bytes))
}

pub fn alignment(
    sema: &Semantics<'_, RootDatabase>,
    source: &SourceFile,
    span: Span,
    requested: u64,
) -> Result<Answer, Reason> {
    let expression = node::<ast::Expr>(source, span).ok_or(Reason::NoNode)?;
    let pointer = sema
        .type_of_expr(&expression)
        .ok_or(Reason::UnknownType)?
        .original;
    let ty = pointer.remove_raw_ptr().ok_or(Reason::UnknownType)?;
    if ty.contains_unknown() {
        return Err(Reason::UnknownType);
    }
    let krate = sema
        .scope(expression.syntax())
        .ok_or(Reason::Unresolved)?
        .krate();
    let sized = Trait::lang(sema.db, krate, LangItem::Sized).ok_or(Reason::Unresolved)?;
    if !ty.impls_trait(sema.db, sized, &[]) {
        return Err(Reason::UnknownLayout);
    }
    let layout = ty
        .layout(sema.db)
        .map_err(|_layout_error| Reason::UnknownLayout)?;
    Ok(Answer::Holds(layout.align() >= requested))
}

pub fn large_result_alias(
    sema: &Semantics<'_, RootDatabase>,
    source: &SourceFile,
    span: Span,
    bytes: u64,
) -> Result<Answer, Reason> {
    let written = node::<ast::Type>(source, span).ok_or(Reason::NoNode)?;
    let ast::Type::PathType(path) = &written else {
        return Ok(Answer::Holds(false));
    };
    let PathResolution::Def(ModuleDef::TypeAlias(alias)) = sema
        .resolve_path(&path.path().ok_or(Reason::NoNode)?)
        .ok_or(Reason::Unresolved)?
    else {
        return Ok(Answer::Holds(false));
    };
    let db = sema.db;
    if !alias.module(db).krate(db).origin(db).is_local() {
        return Ok(Answer::Holds(false));
    }
    let ty = sema.resolve_type(&written).ok_or(Reason::UnknownType)?;
    if ty
        .as_adt()
        .and_then(|adt| crate::definition::builtin_path(db, ModuleDef::Adt(adt)))
        .as_deref()
        != Some("result::Result")
    {
        return Ok(Answer::Holds(false));
    }
    let error = ty.type_arguments().nth(1).ok_or(Reason::UnknownType)?;
    if error.contains_unknown() || !error.generic_params(db).is_empty() {
        return Err(Reason::UnknownType);
    }
    let layout = error.layout(db).map_err(|_| Reason::UnknownLayout)?;
    Ok(Answer::Holds(layout.size() >= bytes))
}

pub fn std_reexport(
    sema: &Semantics<'_, RootDatabase>,
    source: &SourceFile,
    span: Span,
) -> Result<Answer, Reason> {
    let path = node::<ast::Path>(source, span).ok_or(Reason::NoNode)?;
    let root = path
        .qualifier()
        .and_then(|module| module.qualifier())
        .ok_or(Reason::NoNode)?;
    let PathResolution::Def(ModuleDef::Module(module)) =
        sema.resolve_path(&root).ok_or(Reason::Unresolved)?
    else {
        return Ok(Answer::Listed(None));
    };
    let db = sema.db;
    let krate = module.krate(db);
    if module.parent(db).is_some()
        || !krate.is_builtin(db)
        || krate
            .display_name(db)
            .is_none_or(|name| name.canonical_name().as_str() != "std")
    {
        return Ok(Answer::Listed(None));
    }
    let PathResolution::Def(item @ (ModuleDef::Adt(_) | ModuleDef::TypeAlias(_))) =
        sema.resolve_path(&path).ok_or(Reason::Unresolved)?
    else {
        return Ok(Answer::Listed(None));
    };
    let Some(canonical) = crate::definition::builtin_path(db, item) else {
        return Ok(Answer::Listed(None));
    };
    let origin = item
        .module(db)
        .and_then(|m| m.krate(db).display_name(db))
        .ok_or(Reason::Unresolved)?;
    Ok(Answer::Listed(Some(format!(
        "{}::{canonical}",
        origin.canonical_name().as_str()
    ))))
}
