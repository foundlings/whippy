//! Prove that a local declarative macro forwards its written option_env unwrap.
use crate::extraction::Sema;
use ra_ap_hir::MacroKind;
use ra_ap_syntax::{AstNode, Edition, ast};
use whippy_evidence::{Answer, Reason};

pub fn of(sema: &Sema<'_>, call: &ast::MacroCall) -> Result<Answer, Reason> {
    let item = sema.resolve_macro_call(call).ok_or(Reason::Unresolved)?;
    let file = sema.original_range(call.syntax()).file_id.file_id(sema.db);
    if item.kind(sema.db) != MacroKind::Declarative
        || crate::macro_scope::local(sema, item, file).is_none()
    {
        return Ok(Answer::Holds(false));
    }
    let tree = call.token_tree().ok_or(Reason::NoNode)?;
    let text = tree.syntax().text().to_string();
    let inner = text.get(1..text.len().checked_sub(1).ok_or(Reason::NoNode)?)
        .ok_or(Reason::NoNode)?;
    if inner.trim().is_empty() {
        return Ok(Answer::Holds(false));
    }
    let parsed = ast::Expr::parse(inner, Edition::Edition2024);
    if !parsed.errors().is_empty() {
        return Ok(Answer::Holds(false));
    }
    let Some(ast::Expr::MethodCallExpr(method)) = ast::Expr::cast(parsed.syntax_node()) else {
        return Ok(Answer::Holds(false));
    };
    let Some(name) = method.name_ref() else {
        return Err(Reason::NoNode);
    };
    if !matches!(name.text(), "unwrap" | "expect") {
        return Ok(Answer::Holds(false));
    }
    if method
        .arg_list()
        .ok_or(Reason::NoNode)?
        .args()
        .count()
        != if name.text() == "expect" { 1 } else { 0 }
    {
        return Ok(Answer::Holds(false));
    }
    let offset = tree.syntax().text_range().start() + 1.into();
    let range = name.syntax().text_range();
    let mapped = tree
        .syntax()
        .covering_element(ra_ap_syntax::TextRange::new(
            offset + range.start(),
            offset + range.end(),
        ));
    let Some(token) = mapped.into_token().filter(|token| token.text() == name.text()) else {
        return Err(Reason::NoNode);
    };
    let forwarded = sema.descend_into_macros(token).into_iter().any(|expanded| {
        let expanded_name = expanded.text();
        if !matches!(expanded_name, "unwrap" | "expect") {
            return false;
        }
        let Some(method) = expanded
            .parent()
            .and_then(|node| node.parent())
            .and_then(ast::MethodCallExpr::cast)
        else {
            return false;
        };
        let Some(ast::Expr::MacroExpr(receiver)) = method.receiver() else {
            return false;
        };
        let Some(invocation) = receiver.macro_call() else {
            return false;
        };
        let Some(resolved) = sema.resolve_macro_call(&invocation) else {
            return false;
        };
        resolved.kind(sema.db) == MacroKind::DeclarativeBuiltIn
            && resolved.module(sema.db).krate(sema.db).is_builtin(sema.db)
            && resolved.name(sema.db).as_str() == "option_env"
    });
    Ok(Answer::Holds(forwarded))
}
