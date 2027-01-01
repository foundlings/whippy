use ra_ap_hir::{AsAssocItem, AssocItemContainer, ModuleDef, Semantics};
use ra_ap_ide_db::RootDatabase;
use ra_ap_syntax::{AstNode, SourceFile, ast};
use whippy_evidence::{Answer, Reason, Span};

use crate::answer::node;
use crate::candidate::Exported;

pub fn exported_adt(
    sema: &Semantics<'_, RootDatabase>,
    source: &SourceFile,
    span: Span,
    known: &mut Exported,
) -> Result<Answer, Reason> {
    let parent = node::<ast::Name>(source, span)
        .and_then(|name| name.syntax().parent())
        .ok_or(Reason::NoNode)?;
    let adt = if let Some(item) = ast::Struct::cast(parent.clone()) {
        ra_ap_hir::Adt::Struct(sema.to_def(&item).ok_or(Reason::Unresolved)?)
    } else if let Some(item) = ast::Enum::cast(parent) {
        ra_ap_hir::Adt::Enum(sema.to_def(&item).ok_or(Reason::Unresolved)?)
    } else {
        return Err(Reason::NoNode);
    };
    let krate = adt.module(sema.db).krate(sema.db);
    known
        .externally_contains(sema, krate, ModuleDef::Adt(adt))
        .map(Answer::Holds)
        .ok_or(Reason::Unresolved)
}

pub fn exported_trait_method(
    sema: &Semantics<'_, RootDatabase>,
    source: &SourceFile,
    span: Span,
    known: &mut Exported,
) -> Result<Answer, Reason> {
    let name = node::<ast::Name>(source, span).ok_or(Reason::NoNode)?;
    let written = name
        .syntax()
        .parent()
        .and_then(ast::Fn::cast)
        .ok_or(Reason::NoNode)?;
    let function = sema.to_def(&written).ok_or(Reason::Unresolved)?;
    let db = sema.db;
    let AssocItemContainer::Impl(owner) = function
        .as_assoc_item(db)
        .ok_or(Reason::Unresolved)?
        .container(db)
    else {
        return Err(Reason::NoNode);
    };
    let krate = owner.module(db).krate(db);
    let target = owner.self_ty(db).as_adt().ok_or(Reason::UnknownType)?;
    let interface = owner.trait_(db).ok_or(Reason::Unresolved)?;
    if target.module(db).krate(db) != krate || interface.module(db).krate(db) != krate {
        return Err(Reason::Unresolved);
    }
    let public_type = known
        .externally_contains(sema, krate, ModuleDef::Adt(target))
        .ok_or(Reason::Unresolved)?;
    let public_trait = known
        .externally_contains(sema, krate, ModuleDef::Trait(interface))
        .ok_or(Reason::Unresolved)?;
    Ok(Answer::Holds(public_type && public_trait))
}

pub fn exported_function(
    sema: &Semantics<'_, RootDatabase>,
    source: &SourceFile,
    span: Span,
    known: &mut Exported,
) -> Result<Answer, Reason> {
    let name = node::<ast::Name>(source, span).ok_or(Reason::NoNode)?;
    let written = name
        .syntax()
        .parent()
        .and_then(ast::Fn::cast)
        .ok_or(Reason::NoNode)?;
    let function = sema.to_def(&written).ok_or(Reason::Unresolved)?;
    let exported = match function
        .as_assoc_item(sema.db)
        .map(|item| item.container(sema.db))
    {
        Some(AssocItemContainer::Trait(owner)) => known.contains(
            sema,
            function.module(sema.db).krate(sema.db),
            ModuleDef::Trait(owner),
        ),
        None | Some(AssocItemContainer::Impl(_)) => {
            crate::candidate::exported(sema, function, known)
        },
    };
    Ok(Answer::Holds(exported))
}

pub fn result_return(
    sema: &Semantics<'_, RootDatabase>,
    source: &SourceFile,
    span: Span,
) -> Result<Answer, Reason> {
    let written = node::<ast::Type>(source, span).ok_or(Reason::NoNode)?;
    let ty = sema.resolve_type(&written).ok_or(Reason::UnknownType)?;
    if ty.is_unknown() {
        return Err(Reason::UnknownType);
    }
    Ok(Answer::Holds(ty.as_adt().is_some_and(|adt| {
        crate::definition::builtin_path(sema.db, ModuleDef::Adt(adt)).as_deref()
            == Some("result::Result")
    })))
}
