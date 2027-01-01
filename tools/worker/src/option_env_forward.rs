//! Prove that a local declarative macro forwards its written option_env unwrap.
use crate::extraction::Sema;
use ra_ap_hir::MacroKind;
use ra_ap_syntax::{AstNode, ast};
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
    let token = tree
        .syntax()
        .children_with_tokens()
        .filter_map(|part| part.into_token())
        .find(|token| matches!(token.text(), "unwrap" | "expect"))
        .ok_or(Reason::NoNode)?;
    for expanded in sema.descend_into_macros(token) {
        let Some(method) = expanded
            .parent()
            .and_then(|node| node.parent())
            .and_then(ast::MethodCallExpr::cast)
        else {
            continue;
        };
        if crate::builtin_option_env::check(sema, &method).ok_or(Reason::Unresolved)? {
            return Ok(Answer::Holds(true));
        }
    }
    Ok(Answer::Holds(false))
}
