//! Resolve whether a written borrowed iterator method has matching IntoIterator support.
use ra_ap_hir::{AsAssocItem, AssocItemContainer, LangItem, ModuleDef, Mutability, Trait};
use ra_ap_ide_db::RootDatabase;
use ra_ap_syntax::{
    ast::{HasName, HasGenericParams},
    SourceFile, ast,
};
use whippy_evidence::{Answer, Reason, Span};

use crate::candidate::Exported;

pub fn of(
    sema: &ra_ap_hir::Semantics<'_, RootDatabase>,
    source: &SourceFile,
    span: Span,
    known: &mut Exported,
) -> Result<Answer, Reason> {
    let written = crate::answer::node::<ast::Fn>(source, span).ok_or(Reason::NoNode)?;
    let Some(name) = written.name() else {
        return Err(Reason::NoNode);
    };
    let mutable = match name.text() {
        "iter" => false,
        "iter_mut" => true,
        _ => return Ok(Answer::Holds(false)),
    };
    if written.async_token().is_some()
        || written
            .generic_param_list()
            .is_some_and(|list| list.generic_params().next().is_some())
        || written
            .param_list()
            .is_none_or(|parameters| parameters.params().next().is_some())
        || written
            .ret_type()
            .and_then(|return_type| return_type.ty())
            .is_some_and(|ty| matches!(ty, ast::Type::ImplTraitType(_)))
    {
        return Ok(Answer::Holds(false));
    }
    let method = sema.to_def(&written).ok_or(Reason::Unresolved)?;
    let db = sema.db;
    let Some(receiver) = method.self_param(db) else {
        return Ok(Answer::Holds(false));
    };
    if receiver.access(db)
        != if mutable {
            ra_ap_hir::Access::Exclusive
        } else {
            ra_ap_hir::Access::Shared
        }
    {
        return Ok(Answer::Holds(false));
    }
    let Some(AssocItemContainer::Impl(owner)) =
        method.as_assoc_item(db).map(|item| item.container(db))
    else {
        return Ok(Answer::Holds(false));
    };
    if owner.trait_(db).is_some() {
        return Ok(Answer::Holds(false));
    }
    let Some(adt) = owner.self_ty(db).as_adt() else {
        return Ok(Answer::Holds(false));
    };
    let krate = adt.module(db).krate(db);
    if !known
        .externally_contains(sema, krate, ModuleDef::Adt(adt))
        .ok_or(Reason::Unresolved)?
    {
        return Ok(Answer::Holds(false));
    }
    let result = method.ret_type(db);
    if result.contains_unknown() {
        return Err(Reason::UnknownType);
    }
    let iterator = Trait::lang(db, krate, LangItem::Iterator).ok_or(Reason::Unresolved)?;
    if !result.impls_trait(db, iterator, &[]) {
        return Ok(Answer::Holds(false));
    }
    let into_iterator = Trait::lang(db, krate, LangItem::IntoIterator).ok_or(Reason::Unresolved)?;
    let reference = owner.self_ty(db).add_reference(
        db,
        if mutable {
            Mutability::Mut
        } else {
            Mutability::Shared
        },
    );
    Ok(Answer::Holds(!reference.impls_trait(
        db,
        into_iterator,
        &[],
    )))
}
