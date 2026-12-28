//! Resolve derive identities only. No procedural expansion is requested.
use ra_ap_hir::Semantics;
use ra_ap_ide_db::RootDatabase;
use ra_ap_syntax::{SyntaxKind, ast};
use whippy_evidence::{Answer, Expansion, Provenance, Reason, Site, Span, Written};

pub fn resolve(
    sema: &Semantics<'_, RootDatabase>,
    attr: &ast::Attr,
    listed: &crate::listed::Listed,
) -> Result<Answer, Reason> {
    let meta = attr.meta().ok_or(Reason::NoNode)?;
    let (_, tree) = meta.as_simple_call().ok_or(Reason::NoNode)?;
    let mut items = sema
        .resolve_derive_macro(&meta)
        .ok_or(Reason::Unresolved)?
        .into_iter();
    let mut out = Expansion::default();
    let mut tokens = ast::TokenTreeChildren::new(&tree);
    while let Some(first) = tokens.next() {
        let first = first.into_token().ok_or(Reason::NoNode)?;
        let mut range = first.text_range();
        if first.kind() == SyntaxKind::COMMA {
            return Err(Reason::NoNode);
        }
        for token in tokens.by_ref() {
            let token = token.into_token().ok_or(Reason::NoNode)?;
            if token.kind() == SyntaxKind::COMMA {
                break;
            }
            range = range.cover(token.text_range());
        }
        let Some(item) = items.next().ok_or(Reason::Unresolved)? else {
            continue;
        };
        let (definition, _) =
            crate::expansion::definition(sema, item, listed).ok_or(Reason::Unresolved)?;
        out.sites.push(Site {
            at: Span {
                start: range.start().into(),
                end: range.end().into(),
            },
            written: Written::Caller,
            provenance: Provenance::Source,
            definition,
            receiver: None,
            defined_at: None,
        });
    }
    if items.next().is_some() {
        return Err(Reason::Unresolved);
    }
    Ok(Answer::Expansion(out))
}
