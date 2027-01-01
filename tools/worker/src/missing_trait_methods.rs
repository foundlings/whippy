//! Resolve implemented and provided methods in the active crate graph.
use crate::extraction::Sema;
use ra_ap_hir::{AssocItem, LangItem, Trait};
use ra_ap_syntax::{SourceFile, ast};
use whippy_evidence::{Answer, Reason, Span, ProvidedMethod};

pub fn of(sema: &Sema<'_>, source: &SourceFile, span: Span) -> Result<Answer, Reason> {
    let implementation = crate::answer::node::<ast::Impl>(source, span).ok_or(Reason::NoNode)?;
    let hir_impl = sema.to_def(&implementation).ok_or(Reason::Unresolved)?;
    let db = sema.db;
    let owner = hir_impl.trait_(db).ok_or(Reason::Unresolved)?;
    let implemented = hir_impl
        .items(db)
        .into_iter()
        .filter_map(|item| item.name(db))
        .collect::<std::collections::HashSet<_>>();
    let ord = Trait::lang(db, hir_impl.module(db).krate(db), LangItem::Ord) == Some(owner);
    let missing = owner
        .items(db)
        .into_iter()
        .filter_map(|item| {
            let AssocItem::Function(method) = item else {
                return None;
            };
            let name = method.name(db);
            if method.is_unstable(db) || !method.has_body(db) || implemented.contains(&name) {
                return None;
            }
            let since = match (ord, name.as_str()) {
                (true, "max" | "min") => Some((1, 21)),
                (true, "clamp") => Some((1, 50)),
                _ => None,
            };
            Some(ProvidedMethod {
                name: name.as_str().to_owned(),
                since,
            })
        })
        .collect();
    Ok(Answer::MissingTraitMethods(missing))
}
