//! Resolve standard library calls written in assertion macro arguments or templates.
use ra_ap_hir::MacroKind;
use ra_ap_syntax::{AstNode, SyntaxNode, TextRange, ast, ast::HasArgList};
use whippy_evidence::{Reason, Span};

use crate::extraction::Sema;

fn span(range: TextRange) -> Span {
    Span {
        start: range.start().into(),
        end: range.end().into(),
    }
}

/// Inspect one expansion, retaining only calls whose endpoints map to the same
/// argument list or the same selected local definition.
pub(crate) fn definitions(
    sema: &Sema<'_>,
    call: &ast::MacroCall,
) -> Result<Vec<(Span, SyntaxNode)>, Reason> {
    let item = sema.resolve_macro_call(call).ok_or(Reason::Unresolved)?;
    if !matches!(
        item.kind(sema.db),
        MacroKind::Declarative | MacroKind::DeclarativeBuiltIn
    ) || crate::macro_scope::visible(sema, call, item) != Some(item)
    {
        return Ok(Vec::new());
    }
    let file = sema.original_range(call.syntax()).file_id.file_id(sema.db);
    let template = crate::macro_scope::local(sema, item, file).and_then(|def| def.token_tree());
    if template.is_none()
        && !(item.module(sema.db).krate(sema.db).is_builtin(sema.db)
            && matches!(
                item.name(sema.db).as_str(),
                "assert" | "assert_eq" | "assert_ne"
            ))
    {
        return Ok(Vec::new());
    }
    let arguments = call.token_tree().ok_or(Reason::NoNode)?;
    let expansion = sema
        .expand_macro_call(call)
        .ok_or(Reason::Unresolved)?
        .value;
    let mut out = Vec::new();
    for (index, node) in expansion.descendants().enumerate() {
        if index >= 50_000 {
            return Err(Reason::Unresolved);
        }
        let (first, last) = if let Some(free) = ast::CallExpr::cast(node.clone()) {
            let Some(ast::Expr::PathExpr(callee)) = free.expr() else {
                continue;
            };
            let path = callee.path().ok_or(Reason::NoNode)?;
            (path.syntax().first_token(), path.syntax().last_token())
        } else if let Some(method) = ast::MethodCallExpr::cast(node.clone()) {
            (
                method.name_ref().and_then(|n| n.syntax().first_token()),
                method.arg_list().and_then(|args| args.r_paren_token()),
            )
        } else {
            continue;
        };
        let (Some(first), Some(last)) = (first, last) else {
            return Err(Reason::NoNode);
        };
        let Some(range) = std::iter::once(&arguments)
            .chain(template.as_ref())
            .find_map(|tree| {
                let start = crate::template::mapped(sema, file, tree, &first)?
                    .text_range()
                    .start();
                let end = crate::template::mapped(sema, file, tree, &last)?
                    .text_range()
                    .end();
                (start < end).then(|| TextRange::new(start, end))
            })
        else {
            continue;
        };
        let definition = if let Some(method) = ast::MethodCallExpr::cast(node.clone()) {
            crate::stable_method::definition(sema, &method)?
        } else {
            let Some(ast::Expr::PathExpr(callee)) =
                ast::CallExpr::cast(node).and_then(|c| c.expr())
            else {
                continue;
            };
            crate::stable_path::definition(sema, &callee.path().ok_or(Reason::NoNode)?)?
        };
        if let Some(definition) = definition {
            out.push((span(range), definition));
        }
    }
    Ok(out)
}
