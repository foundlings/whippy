use ra_ap_hir::{AsAssocItem, AssocItemContainer, ModuleDef, Visibility};
use ra_ap_ide_db::RootDatabase;
use ra_ap_syntax::{SourceFile, ast};
use whippy_evidence::{Answer, Reason, Span};

use crate::candidate::{self, Exported};

/// Whether a written method returning `Self` needs `#[must_use]`.
pub fn of(
    sema: &ra_ap_hir::Semantics<'_, RootDatabase>,
    source: &SourceFile,
    span: Span,
    known: &mut Exported,
) -> Result<Answer, Reason> {
    let written = crate::answer::node::<ast::Fn>(source, span).ok_or(Reason::NoNode)?;
    let function = sema.to_def(&written).ok_or(Reason::Unresolved)?;
    let db = sema.db;
    if function.self_param(db).is_none() || function.visibility(db) != Visibility::Public {
        return Ok(Answer::Holds(false));
    }
    let item = function.as_assoc_item(db).ok_or(Reason::Unresolved)?;
    match item.container(db) {
        AssocItemContainer::Trait(trait_) => {
            let krate = trait_.module(db).krate(db);
            if !known.contains(sema, krate, ModuleDef::Trait(trait_)) {
                return Ok(Answer::Holds(false));
            }
            let result = function.ret_type(db);
            if result.contains_unknown() {
                return Err(Reason::UnknownType);
            }
            let trait_marked = sema
                .source(trait_)
                .is_some_and(|found| crate::resolved::marked(&found.value));
            Ok(Answer::Holds(!trait_marked))
        }
        AssocItemContainer::Impl(container) => {
            if container.trait_(db).is_some() {
                return Ok(Answer::Holds(false));
            }
            let self_ty = container.self_ty(db);
            if self_ty.is_unknown() {
                return Err(Reason::UnknownType);
            }
            let Some(adt) = self_ty.as_adt() else {
                return Ok(Answer::Holds(false));
            };
            let krate = adt.module(db).krate(db);
            if !candidate::exported(sema, function, known)
                || !known.contains(sema, krate, ModuleDef::Adt(adt))
            {
                return Ok(Answer::Holds(false));
            }
            let result = function.ret_type(db);
            if result.contains_unknown() {
                return Err(Reason::UnknownType);
            }
            if result != self_ty {
                return Ok(Answer::Holds(false));
            }
            let marked = sema
                .source(adt)
                .is_some_and(|found| crate::resolved::marked(&found.value));
            Ok(Answer::Holds(!marked))
        }
    }
}
