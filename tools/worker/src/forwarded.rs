//! Check all occurrences before replacing a written macro argument.
use ra_ap_hir::Semantics;
use ra_ap_ide_db::RootDatabase;
use ra_ap_syntax::{AstNode, SourceFile, TextRange, ast};
use whippy_evidence::{Answer, Reason, Span};

pub(crate) fn of(
    sema: &Semantics<'_, RootDatabase>,
    source: &SourceFile,
    span: Span,
    expected: &str,
    accepts: fn(&Semantics<'_, RootDatabase>, &ast::MacroCall) -> Result<bool, Reason>,
) -> Result<Answer, Reason> {
    let range = TextRange::new(span.start.into(), span.end.into());
    if !source.syntax().text_range().contains_range(range) {
        return Err(Reason::NoNode);
    }
    let outer = source
        .syntax()
        .covering_element(range)
        .ancestors()
        .find_map(ast::MacroCall::cast)
        .ok_or(Reason::NoNode)?;
    let definition = sema.resolve_macro_call(&outer).ok_or(Reason::Unresolved)?;
    if definition.is_proc_macro()
        || !definition
            .module(sema.db)
            .krate(sema.db)
            .origin(sema.db)
            .is_local()
        || crate::macro_scope::visible(sema, &outer, definition) != Some(definition)
    {
        return Ok(Answer::Holds(false));
    }
    let file = sema.original_range(outer.syntax()).file_id;
    let root = sema
        .expand_macro_call(&outer)
        .ok_or(Reason::Unresolved)?
        .value;
    let mut seen = false;
    for nested in root.descendants().filter_map(ast::MacroCall::cast) {
        // An argument forwarded into another token tree is invisible to this
        // expansion's expression walk. It may require the original collection.
        if nested.token_tree().is_some_and(|tree| {
            tree.syntax()
                .descendants_with_tokens()
                .filter_map(|part| part.into_token())
                .any(|token| {
                    token.kind() == ra_ap_syntax::SyntaxKind::IDENT && token.text() == expected
                })
        }) {
            return Ok(Answer::Holds(false));
        }
        let Some(mapped) = sema.original_range_opt(nested.syntax()) else {
            continue;
        };
        if mapped.file_id != file || mapped.range != range {
            continue;
        }
        let inner = sema.resolve_macro_call(&nested).ok_or(Reason::Unresolved)?;
        if inner.is_proc_macro()
            || !inner.module(sema.db).krate(sema.db).is_builtin(sema.db)
            || inner.name(sema.db).as_str() != expected
            || !accepts(sema, &nested)?
        {
            return Ok(Answer::Holds(false));
        }
        seen = true;
    }
    Ok(Answer::Holds(seen))
}
