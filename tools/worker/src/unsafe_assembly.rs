//! Recognize standard inline assembly calls that have no operands.
use ra_ap_hir::Semantics;
use ra_ap_ide_db::RootDatabase;
use ra_ap_syntax::{AstNode, SyntaxKind, ast};
use whippy_evidence::Reason;

pub fn matches(sema: &Semantics<'_, RootDatabase>, call: &ast::MacroCall) -> Result<bool, Reason> {
    let item = sema.resolve_macro_call(call).ok_or(Reason::Unresolved)?;
    let krate = item.module(sema.db).krate(sema.db);
    if !krate.is_builtin(sema.db) || item.name(sema.db).as_str() != "asm" {
        return Ok(false);
    }

    let tree = call.token_tree().ok_or(Reason::NoNode)?;
    let mut tokens = tree
        .syntax()
        .children_with_tokens()
        .filter(|element| !element.kind().is_trivia());
    Ok(matches!(
        tokens.next().map(|part| part.kind()),
        Some(SyntaxKind::L_PAREN | SyntaxKind::L_BRACK | SyntaxKind::L_CURLY)
    ) && tokens
        .next()
        .is_some_and(|part| part.kind() == SyntaxKind::STRING)
        && matches!(
            tokens.next().map(|part| part.kind()),
            Some(SyntaxKind::R_PAREN | SyntaxKind::R_BRACK | SyntaxKind::R_CURLY)
        )
        && tokens.next().is_none())
}
