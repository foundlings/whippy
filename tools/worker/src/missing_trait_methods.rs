use crate::extraction::Sema;
use ra_ap_hir::AssocItem;
use ra_ap_ide_db::RootDatabase;
use ra_ap_syntax::{AstNode, SourceFile, ast, ast::HasAttrs};
use whippy_evidence::{Answer, Reason, Span};

fn name(item: AssocItem, db: &RootDatabase) -> Option<String> {
    item.name(db).map(|name| name.to_string())
}

fn scoped_msrv(implementation: &ast::Impl) -> Option<(u16, u16)> {
    implementation
        .attrs()
        .find_map(|attribute| {
            let text = attribute.syntax().text().to_string();
            let value = text.strip_prefix("#[clippy::msrv = ")?.trim_end_matches(']');
            let value = value.trim_matches('"');
            let mut components = value.split('.');
            let major = components.next()?;
            let minor = components.next()?;
            Some((major.parse().ok()?, minor.parse().ok()?))
        })
}

pub fn of(sema: &Sema<'_>, source: &SourceFile, span: Span) -> Result<Answer, Reason> {
    let implementation = crate::answer::node::<ast::Impl>(source, span).ok_or(Reason::NoNode)?;
    if implementation.attrs().any(|attribute| {
        let text = attribute.syntax().text().to_string();
        text.contains("allow(clippy::missing_trait_methods)")
    }) {
        return Ok(Answer::MissingTraitMethods(Vec::new()));
    }
    let hir_impl = sema.to_def(&implementation).ok_or(Reason::Unresolved)?;
    let trait_ = hir_impl.trait_(sema.db).ok_or(Reason::Unresolved)?;
    let implemented = hir_impl
        .items(sema.db)
        .into_iter()
        .filter_map(|item| name(item, sema.db))
        .collect::<std::collections::BTreeSet<_>>();
    let ord_trait = trait_.name(sema.db).to_string() == "Ord";
    let old_ord_default = scoped_msrv(&implementation)
        .is_some_and(|(major, minor)| (major, minor) < (1, 21));
    let missing = trait_
        .items(sema.db)
        .into_iter()
        .filter(|item| matches!(item, AssocItem::Function(function) if function.has_body(sema.db)))
        .filter_map(|item| name(item, sema.db))
        .filter(|method| !implemented.contains(method))
        .filter(|method| !(ord_trait && old_ord_default && method == "is_empty"))
        .collect();
    Ok(Answer::MissingTraitMethods(missing))
}
