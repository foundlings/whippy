//! Map fallbacks with an exact caller-written span in supported expansions.
use crate::{answer::node, macro_operand::builtin_macro, macro_scope, map_fallback};
use ra_ap_hir::Semantics;
use ra_ap_ide_db::RootDatabase;
use ra_ap_syntax::{AstNode, NodeOrToken, SourceFile, TextRange, ast};
use whippy_evidence::{Answer, MapFallbackForm, Reason, Span};

type Sema<'a> = Semantics<'a, RootDatabase>;

pub(crate) fn of(
    sema: &Sema<'_>,
    source: &SourceFile,
    span: Span,
    form: MapFallbackForm,
) -> Result<Answer, Reason> {
    let call = node::<ast::MacroCall>(source, span).ok_or(Reason::NoNode)?;
    let item = sema.resolve_macro_call(&call).ok_or(Reason::Unresolved)?;
    let origin = sema.original_range(call.syntax()).file_id;
    let tree = call.token_tree().ok_or(Reason::NoNode)?;
    let formatting = builtin_macro(sema, &call).is_some_and(|item| {
        matches!(
            item.name(sema.db).as_str(),
            "print"
                | "println"
                | "eprint"
                | "eprintln"
                | "format"
                | "format_args"
                | "write"
                | "writeln"
        )
    });
    let local = !formatting
        && !item.is_proc_macro()
        && macro_scope::visible(sema, &call, item) == Some(item)
        && macro_scope::local(sema, item, origin.file_id(sema.db)).is_some();
    if !formatting && !local {
        return Ok(Answer::Spans(Vec::new()));
    }

    // Local forwarding can only supply the complete expression inside the
    // invocation. A constituent subexpression cannot prove a written chain.
    let argument = if local {
        let mut tokens = tree
            .syntax()
            .descendants_with_tokens()
            .filter_map(NodeOrToken::into_token)
            .filter(|token| !token.kind().is_trivia());
        tokens.next().ok_or(Reason::NoNode)?;
        let mut contents = tokens.collect::<Vec<_>>();
        contents.pop().ok_or(Reason::NoNode)?;
        let low = contents.first().ok_or(Reason::NoNode)?.text_range().start();
        let high = contents.last().ok_or(Reason::NoNode)?.text_range().end();
        Some(TextRange::new(low, high))
    } else {
        None
    };

    let mut calls = vec![(call, 0_u8)];
    let mut spans = Vec::new();
    while let Some((call, depth)) = calls.pop() {
        let expanded = sema.expand_macro_call(&call).ok_or(Reason::Unresolved)?;
        for node in expanded.value.descendants() {
            if let Some(method) = ast::MethodCallExpr::cast(node.clone()) {
                let Some(name) = method.name_ref() else {
                    continue;
                };
                let is_default = name.text() == "unwrap_or_default";
                if !matches!(
                    name.text(),
                    "unwrap_or" | "unwrap_or_else" | "unwrap_or_default"
                ) || (is_default && form == MapFallbackForm::Explicit)
                    || (local && !is_default)
                {
                    continue;
                }
                let Some(mapped) = sema.original_range_opt(method.syntax()) else {
                    continue;
                };
                if mapped.file_id != origin
                    || !tree.syntax().text_range().contains_range(mapped.range)
                    || argument.is_some_and(|argument| argument != mapped.range)
                    || !map_fallback::check(sema, method)?
                {
                    continue;
                }
                spans.push(Span {
                    start: mapped.range.start().into(),
                    end: mapped.range.end().into(),
                });
            } else if formatting
                && depth < 4
                && let Some(nested) = ast::MacroCall::cast(node)
                && builtin_macro(sema, &nested).is_some()
            {
                calls.push((nested, depth.saturating_add(1)));
            }
        }
    }
    if local && spans.len() != 1 {
        return Ok(Answer::Spans(Vec::new()));
    }
    Ok(Answer::Spans(spans))
}
