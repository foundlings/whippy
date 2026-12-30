//! Locate standard matches calls in written code or a selected local macro arm.
use crate::{answer::node, extraction::Sema};
use ra_ap_syntax::{AstNode, SourceFile, TextRange, ast};
use ra_ap_vfs::FileId;
use whippy_evidence::{Answer, Reason, Span};

fn span(range: TextRange) -> Span {
    Span {
        start: range.start().into(),
        end: range.end().into(),
    }
}

pub(crate) fn of(
    sema: &Sema<'_>,
    file: FileId,
    source: &SourceFile,
    query: Span,
) -> Result<Answer, Reason> {
    let call = node::<ast::MacroCall>(source, query).ok_or(Reason::NoNode)?;
    let resolve = |call: &ast::MacroCall| {
        let item = sema.resolve_macro_call(call)?;
        crate::macro_scope::visible(sema, call, item)
    };
    let standard = |item: ra_ap_hir::Macro| {
        item.name(sema.db).as_str() == "matches"
            && item.module(sema.db).krate(sema.db).is_builtin(sema.db)
    };
    let item = resolve(&call).ok_or(Reason::Unresolved)?;
    let mut sites = Vec::new();
    if standard(item) {
        sites.push(span(call.excl_token().ok_or(Reason::NoNode)?.text_range()));
    } else if let Some(definition) = crate::macro_scope::local(sema, item, file) {
        let tree = definition.token_tree().ok_or(Reason::NoNode)?;
        let expansion = sema.expand_macro_call(&call).ok_or(Reason::Unresolved)?;
        for nested in expansion
            .value
            .descendants()
            .filter_map(ast::MacroCall::cast)
        {
            if resolve(&nested).is_some_and(standard)
                && let Some(bang) = nested.excl_token()
                && let Some(token) = crate::template::mapped(sema, file, &tree, &bang)
            {
                sites.push(span(token.text_range()));
            }
        }
    }
    Ok(Answer::Spans(sites))
}
