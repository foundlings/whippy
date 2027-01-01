//! Count trait methods that conflict with one written inherent method.
use ra_ap_hir::{AssocItem, HasSource, Impl, Semantics};
use ra_ap_ide_db::RootDatabase;
use ra_ap_syntax::{AstNode, SourceFile, ast, ast::HasName};
use whippy_evidence::{Answer, Reason, Span};

type Sema<'db> = Semantics<'db, RootDatabase>;

pub fn of(sema: &Sema<'_>, source: &SourceFile, span: Span) -> Result<Answer, Reason> {
    let range = ra_ap_syntax::TextRange::new(span.start.into(), span.end.into());
    let function = crate::answer::node::<ast::Fn>(source, span).ok_or(Reason::NoNode)?;
    if function.syntax().text_range() != range {
        return Err(Reason::NoNode);
    }
    let implementation = function
        .syntax()
        .parent()
        .and_then(ast::AssocItemList::cast)
        .and_then(|items| items.syntax().parent())
        .and_then(ast::Impl::cast)
        .ok_or(Reason::NoNode)?;
    let hir_impl = sema.to_def(&implementation).ok_or(Reason::Unresolved)?;
    if hir_impl.trait_(sema.db).is_some() {
        return Err(Reason::Unresolved);
    }
    let self_type = hir_impl.self_ty(sema.db);
    let Some(owner) = self_type.as_adt() else {
        return Ok(Answer::TraitMethodConflicts(0));
    };
    let name = function.name().ok_or(Reason::NoNode)?;
    let db = sema.db;
    let local_crate = hir_impl.module(db).krate(db);
    let origin = sema.hir_file_for(implementation.syntax());
    let mut prior = false;
    let mut later = 0;
    for candidate in Impl::all_for_type(db, self_type) {
        if candidate.module(db).krate(db) != local_crate
            || candidate.self_ty(db).as_adt() != Some(owner)
        {
            continue;
        }
        let Some(trait_) = candidate.trait_(db) else {
            continue;
        };
        if !trait_.items(db).into_iter().any(|item| {
            matches!(item, AssocItem::Function(method) if method.name(db).as_str() == name.text())
        }) {
            continue;
        }
        // Clippy reports prior conflicts together, then each subsequent one separately.
        let site = candidate.source_with_range(db).ok_or(Reason::Unresolved)?;
        if site.file_id == origin && site.value.0.start() < range.start() {
            prior = true;
        } else {
            later += 1;
        }
    }
    Ok(Answer::TraitMethodConflicts(usize::from(prior) + later))
}
