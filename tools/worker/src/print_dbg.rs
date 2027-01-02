//! Resolve the caller's dbg invocation inside a print or local expression macro.
use ra_ap_hir::Semantics;
use ra_ap_ide_db::RootDatabase;
use ra_ap_syntax::{AstNode, SourceFile, TextRange, ast};
use whippy_evidence::{Answer, Reason, Span};

pub fn of(
    sema: &Semantics<'_, RootDatabase>,
    source: &SourceFile,
    span: Span,
) -> Result<Answer, Reason> {
    let range = TextRange::new(span.start.into(), span.end.into());
    if !source.syntax().text_range().contains_range(range) {
        return Err(Reason::NoNode);
    }
    let call = source
        .syntax()
        .token_at_offset(range.start())
        .right_biased()
        .and_then(|token| token.parent_ancestors().find_map(ast::MacroCall::cast))
        .ok_or(Reason::NoNode)?;
    let outer = sema.resolve_macro_call(&call).ok_or(Reason::Unresolved)?;
    let origin = sema.original_range(call.syntax()).file_id;
    let is_print = outer.module(sema.db).krate(sema.db).is_builtin(sema.db)
        && matches!(
            outer.name(sema.db).as_str(),
            "print" | "println" | "eprint" | "eprintln"
        );
    let is_local_wrapper =
        crate::macro_scope::local(sema, outer, origin.file_id(sema.db)).is_some();
    if !is_print && !is_local_wrapper {
        return Ok(Answer::Holds(false));
    }
    let name = call
        .token_tree()
        .ok_or(Reason::NoNode)?
        .syntax()
        .descendants_with_tokens()
        .filter_map(|part| part.into_token())
        .find(|token| token.text() == "dbg" && range.contains_range(token.text_range()))
        .ok_or(Reason::NoNode)?;
    for expanded in sema.descend_into_macros_exact(name) {
        let Some(inner) = expanded.parent_ancestors().find_map(ast::MacroCall::cast) else {
            continue;
        };
        if !sema
            .original_range_opt(inner.syntax())
            .is_some_and(|mapped| mapped.file_id == origin && mapped.range == range)
        {
            continue;
        }
        // Nested expansion can retain the resolved path without a call ID.
        let item = sema
            .resolve_macro_call(&inner)
            .or_else(|| match sema.resolve_path(&inner.path()?)? {
                ra_ap_hir::PathResolution::Def(ra_ap_hir::ModuleDef::Macro(item)) => Some(item),
                _ => None,
            })
            .ok_or(Reason::Unresolved)?;
        return Ok(Answer::Holds(
            item.module(sema.db).krate(sema.db).is_builtin(sema.db)
                && item.name(sema.db).as_str() == "dbg",
        ));
    }
    Err(Reason::Unresolved)
}
