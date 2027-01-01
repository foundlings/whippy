use ra_ap_hir::ModuleDef;
use ra_ap_syntax::{AstNode, SourceFile, ast};
use whippy_evidence::{Answer, Reason, Span};
use crate::{answer::node, extraction::Sema};

pub fn of(sema: &Sema<'_>, source: &SourceFile, span: Span) -> Result<Answer, Reason> {
    let name = node::<ast::Name>(source, span).ok_or(Reason::NoNode)?;
    let item = name
        .syntax()
        .parent()
        .and_then(ast::Item::cast)
        .ok_or(Reason::NoNode)?;
    let db = sema.db;
    let ty = match item {
        ast::Item::Struct(item) => sema.to_def(&item).map(|adt| adt.ty(db)),
        ast::Item::Enum(item) => sema.to_def(&item).map(|adt| adt.ty(db)),
        ast::Item::Union(item) => sema.to_def(&item).map(|adt| adt.ty(db)),
        ast::Item::TypeAlias(item) => sema.to_def(&item).map(|alias| alias.ty(db)),
        _ => return Err(Reason::NoNode),
    }
    .ok_or(Reason::Unresolved)?;
    let krate = sema.scope(name.syntax()).ok_or(Reason::Unresolved)?.krate();
    let error = krate
        .dependencies(db)
        .into_iter()
        .filter(|dep| dep.name.as_str() == "core" && dep.krate.is_builtin(db))
        .flat_map(|dep| crate::listed::within(db, dep.krate, false, "error::Error"))
        .find_map(|item| {
            if let ModuleDef::Trait(t) = item {
                Some(t)
            } else {
                None
            }
        })
        .ok_or(Reason::Unresolved)?;
    Ok(Answer::Holds(ty.impls_trait(db, error, &[])))
}
