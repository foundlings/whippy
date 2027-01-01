//! Count trait methods that conflict with one written inherent method.
use ra_ap_hir::{AssocItem, Impl, Semantics};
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
    if self_type.as_adt().is_none() {
        return Ok(Answer::TraitMethodConflicts(0));
    }
    let name = function.name().ok_or(Reason::NoNode)?.text().to_string();
    let owner = self_type.as_adt().ok_or(Reason::Unresolved)?;
    let local_crate = hir_impl.module(sema.db).krate(sema.db);
    let count = Impl::all_for_type(sema.db, self_type)
        .into_iter()
        .filter(|candidate| candidate.self_ty(sema.db).as_adt() == Some(owner))
        .filter(|candidate| candidate.module(sema.db).krate(sema.db) == local_crate)
        .filter_map(|implementation| implementation.trait_(sema.db))
        .flat_map(|trait_| trait_.items(sema.db))
        .filter(|item| match item {
            AssocItem::Function(method) => method.name(sema.db).as_str() == name.as_str(),
            AssocItem::Const(_) | AssocItem::TypeAlias(_) => false,
        })
        .count();
    Ok(Answer::TraitMethodConflicts(count))
}
