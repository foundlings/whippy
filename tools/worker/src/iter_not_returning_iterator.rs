//! Resolve whether a written iterator method's return type implements Iterator.
use ra_ap_hir::{LangItem, Trait};
use ra_ap_ide_db::RootDatabase;
use ra_ap_syntax::{SourceFile, ast, ast::HasName};
use whippy_evidence::{Answer, Reason, Span};

pub fn of(
    sema: &ra_ap_hir::Semantics<'_, RootDatabase>,
    source: &SourceFile,
    span: Span,
) -> Result<Answer, Reason> {
    let written = crate::answer::node::<ast::Fn>(source, span).ok_or(Reason::NoNode)?;
    let Some(name) = written.name() else {
        return Err(Reason::NoNode);
    };
    if !matches!(name.text(), "iter" | "iter_mut") {
        return Ok(Answer::Holds(false));
    }
    let method = sema.to_def(&written).ok_or(Reason::Unresolved)?;
    let Some(_receiver) = method.self_param(sema.db) else {
        return Ok(Answer::Holds(false));
    };
    if !matches!(
        method.as_assoc_item(sema.db).map(|item| item.container(sema.db)),
        Some(ra_ap_hir::AssocItemContainer::Impl(owner)) if owner.trait_(sema.db).is_none()
    ) {
        return Ok(Answer::Holds(false));
    }
    let result = method.ret_type(sema.db);
    if result.contains_unknown() {
        return Err(Reason::UnknownType);
    }
    let krate = sema
        .scope(written.syntax())
        .ok_or(Reason::Unresolved)?
        .krate();
    let iterator = Trait::lang(sema.db, krate, LangItem::Iterator).ok_or(Reason::Unresolved)?;
    Ok(Answer::Holds(!result.impls_trait(sema.db, iterator, &[])))
}
