//! Resolve standard library calls written in assertion macro arguments or templates.
use ra_ap_hir::{HirFileId, MacroKind};
use ra_ap_hir_expand::files::InMacroFile;
use ra_ap_syntax::{AstNode, SyntaxNode, TextRange, ast, ast::HasArgList};
use whippy_evidence::{Reason, Span};

use crate::extraction::Sema;

fn span(range: TextRange) -> Span {
    Span {
        start: range.start().into(),
        end: range.end().into(),
    }
}

fn assertion_macro(sema: &Sema<'_>, call: &ast::MacroCall) -> Result<bool, Reason> {
    let resolved = sema.resolve_macro_call(call).ok_or(Reason::Unresolved)?;
    let item = crate::macro_scope::visible(sema, call, resolved).ok_or(Reason::Unresolved)?;
    let name = item.name(sema.db).as_str();
    if !matches!(
        name,
        "assert" | "assert_eq" | "assert_ne" | "debug_assert" | "debug_assert_eq" | "debug_assert_ne"
    ) {
        return Ok(false);
    }
    let defining = item.module(sema.db).krate(sema.db);
    if defining.is_builtin(sema.db)
        && matches!(item.kind(sema.db), MacroKind::Declarative | MacroKind::DeclarativeBuiltIn)
    {
        return Ok(true);
    }
    if item.kind(sema.db) != MacroKind::Declarative
        || sema.scope(call.syntax()).ok_or(Reason::Unresolved)?.krate() != defining
    {
        return Ok(false);
    }
    let file = sema.original_range(call.syntax()).file_id.file_id(sema.db);
    Ok(crate::macro_scope::local(sema, item, file).is_some())
}

fn template_range(
    sema: &Sema<'_>,
    template: &ast::TokenTree,
    expanded: &SyntaxNode,
    range: TextRange,
) -> Option<TextRange> {
    let tokens = expanded
        .descendants_with_tokens()
        .filter_map(|element| element.into_token())
        .filter(|token| range.contains_range(token.text_range()) && !token.kind().is_trivia())
        .collect::<Vec<_>>();
    let first = tokens.first()?;
    let last = tokens.last()?;
    let first = crate::template::mapped(sema, sema.original_range(template.syntax()).file_id.file_id(sema.db), template, first)?;
    let last = crate::template::mapped(sema, sema.original_range(template.syntax()).file_id.file_id(sema.db), template, last)?;
    (first.text_range().end() <= last.text_range().start()).then_some(TextRange::new(
        first.text_range().start(),
        last.text_range().end(),
    ))
}

fn call_site_range(
    sema: &Sema<'_>,
    expanded: &SyntaxNode,
    range: TextRange,
    call: &ast::MacroCall,
    template: Option<&ast::MacroRules>,
    file: HirFileId,
) -> Option<TextRange> {
    let arguments = call.token_tree()?.syntax().text_range();
    let mapped = if let HirFileId::MacroFile(expansion) = sema.hir_file_for(expanded) {
        let (start, _) = InMacroFile::new(expansion, range.start()).original_file_range(sema.db);
        let last_offset = range.end().checked_sub(ra_ap_syntax::TextSize::new(1))?;
        let (last, _) = InMacroFile::new(expansion, last_offset).original_file_range(sema.db);
        (start.file_id == file && last.file_id == file)
            .then_some(TextRange::new(start.range.start(), last.range.end()))
            .filter(|mapped| arguments.contains_range(*mapped))
    } else {
        None
    };
    mapped.or_else(|| {
        template.and_then(|definition| {
            template_range(sema, &definition.token_tree()?, expanded, range)
        })
    })
}

fn path_definition(
    sema: &Sema<'_>,
    call: &ast::CallExpr,
) -> Result<Option<(TextRange, SyntaxNode)>, Reason> {
    let ast::Expr::PathExpr(callee) = call.expr().ok_or(Reason::NoNode)? else {
        return Ok(None);
    };
    let path = callee.path().ok_or(Reason::NoNode)?;
    let Some(definition) = crate::stable_path::definition(sema, &path)? else {
        return Ok(None);
    };
    Ok(Some((path.syntax().text_range(), definition)))
}

fn method_definition(
    sema: &Sema<'_>,
    call: &ast::MethodCallExpr,
) -> Result<Option<(TextRange, SyntaxNode)>, Reason> {
    let Some(definition) = crate::stable_method::definition(sema, call)? else {
        return Ok(None);
    };
    let name = call.name_ref().ok_or(Reason::NoNode)?;
    let args = call.arg_list().ok_or(Reason::NoNode)?;
    Ok(Some((TextRange::new(name.syntax().text_range().start(), args.syntax().text_range().end()), definition)))
}

/// Expand one supported assertion macro and report standard definitions of direct calls.
pub(crate) fn definitions(
    sema: &Sema<'_>,
    call: &ast::MacroCall,
) -> Result<Vec<(Span, SyntaxNode)>, Reason> {
    if !assertion_macro(sema, call)? {
        return Ok(Vec::new());
    }
    let resolved = sema.resolve_macro_call(call).ok_or(Reason::Unresolved)?;
    let item = crate::macro_scope::visible(sema, call, resolved).ok_or(Reason::Unresolved)?;
    let file = sema.original_range(call.syntax()).file_id;
    let template = (item.kind(sema.db) == MacroKind::Declarative)
        .then(|| crate::macro_scope::local(sema, item, file.file_id(sema.db)))
        .flatten();
    let expansion = sema.expand_macro_call(call).ok_or(Reason::Unresolved)?.value;
    let mut out = Vec::new();
    for node in expansion.descendants() {
        if node.ancestors().skip(1).any(|ancestor| ast::MacroCall::can_cast(ancestor.kind())) {
            continue;
        }
        let found = if let Some(free) = ast::CallExpr::cast(node.clone()) {
            path_definition(sema, &free)?
        } else if let Some(method) = ast::MethodCallExpr::cast(node.clone()) {
            method_definition(sema, &method)?
        } else {
            continue;
        };
        let Some((expanded_range, definition)) = found else {
            continue;
        };
        let Some(range) = call_site_range(sema, &node, expanded_range, call, template.as_ref(), file) else {
            continue;
        };
        out.push((span(range), definition));
    }
    Ok(out)
}
