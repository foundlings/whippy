//! Missing inherent iteration methods on exported borrowed IntoIterator types.
use ra_ap_hir::{AssocItem, Impl, LangItem, ModuleDef, Trait};
use ra_ap_ide_db::RootDatabase;
use ra_ap_syntax::{SourceFile, ast};
use whippy_evidence::{Answer, Reason, Span};

use crate::{answer::node, candidate::Exported, extraction::Sema};

fn has_inherent_method(db: &RootDatabase, ty: &ra_ap_hir::Type<'_>, method: &str) -> bool {
    ty.autoderef(db).any(|deref| {
        deref.as_slice().is_some()
            || Impl::all_for_type(db, deref)
                .into_iter()
                .any(|implementation| {
                    implementation.trait_(db).is_none()
                        && implementation.items(db).into_iter().any(|item| {
                            matches!(item, AssocItem::Function(function)
                            if function.name(db).as_str() == method)
                        })
                })
    })
}

pub fn of(
    sema: &Sema<'_>,
    source: &SourceFile,
    span: Span,
    known: &mut Exported,
) -> Result<Answer, Reason> {
    let syntax = node::<ast::Impl>(source, span).ok_or(Reason::NoNode)?;
    let implementation = sema.to_def(&syntax).ok_or(Reason::Unresolved)?;
    let db = sema.db;
    if implementation.is_negative(db) {
        return Ok(Answer::Holds(false));
    }
    let Some(trait_) = implementation.trait_(db) else {
        return Ok(Answer::Holds(false));
    };
    let krate = implementation.module(db).krate(db);
    if Trait::lang(db, krate, LangItem::IntoIterator) != Some(trait_) {
        return Ok(Answer::Holds(false));
    }
    let ty = implementation.self_ty(db);
    if ty.contains_unknown() {
        return Err(Reason::UnknownType);
    }
    let Some((referent, _)) = ty.as_reference() else {
        return Ok(Answer::Holds(false));
    };
    let method = if ty.is_mutable_reference() {
        "iter_mut"
    } else {
        "iter"
    };
    let Some(adt) = referent.as_adt() else {
        return Ok(Answer::Holds(false));
    };
    let exported = known
        .externally_contains(sema, adt.module(db).krate(db), ModuleDef::Adt(adt))
        .ok_or(Reason::Unresolved)?;
    Ok(Answer::Holds(
        exported && !has_inherent_method(db, &referent, method),
    ))
}
