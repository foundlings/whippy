//! Recognize standard inline assembly calls that have no operands.
use ra_ap_hir::Semantics;
use ra_ap_ide_db::RootDatabase;
use ra_ap_syntax::{AstNode, ast};
use whippy_evidence::Reason;

pub fn matches(
    sema: &Semantics<'_, RootDatabase>,
    call: &ast::MacroCall,
) -> Result<bool, Reason> {
    let item = sema.resolve_macro_call(call).ok_or(Reason::Unresolved)?;
    let krate = item.module(sema.db).krate(sema.db);
    if !matches!(
        crate::definition::origin(sema.db, krate),
        whippy_evidence::Origin::Builtin
    )
        || krate
            .display_name(sema.db)
            .is_none_or(|display| display.canonical_name().as_str() != "core")
        || item.name(sema.db).as_str() != "asm"
    {
        return Ok(false);
    }

    let tree = call.token_tree().ok_or(Reason::NoNode)?;
    let mut tokens = tree
        .syntax()
        .children_with_tokens()
        .filter(|element| !element.kind().is_trivia());
    let Some(template) = tokens.next() else {
        return Ok(false);
    };
    Ok(tokens.next().is_none()
        && template
            .as_token()
            .is_some_and(|token| token.kind() == ra_ap_syntax::SyntaxKind::STRING))
}
