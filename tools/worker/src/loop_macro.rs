//! Distinguish terminating macros from opaque transfers in loop bodies.
use crate::{answer::node, extraction::Sema};
use ra_ap_hir::MacroKind;
use ra_ap_syntax::{AstNode, SourceFile, ast};
use whippy_evidence::{Answer, Reason, Span};

pub fn of(sema: &Sema<'_>, source: &SourceFile, span: Span) -> Result<Answer, Reason> {
    let call = node::<ast::MacroCall>(source, span).ok_or(Reason::NoNode)?;
    let item = sema.resolve_macro_call(&call).ok_or(Reason::Unresolved)?;
    let krate = item.module(sema.db).krate(sema.db);
    if krate.is_builtin(sema.db) {
        let name = item.name(sema.db);
        let tokens = call.token_tree().ok_or(Reason::NoNode)?;
        if tokens
            .syntax()
            .descendants_with_tokens()
            .filter_map(ra_ap_syntax::NodeOrToken::into_token)
            .any(|t| {
                matches!(t.text(), "continue" | "return" | "!")
                    || (t.text() == "break" && name.as_str() != "asm")
            })
        {
            return Err(Reason::Unresolved);
        }
        return match name.as_str() {
            "panic" | "unimplemented" | "unreachable" => Ok(Answer::Holds(true)),
            "print" | "println" | "eprintln" | "eprint" | "asm" => Ok(Answer::Holds(false)),
            _ => Err(Reason::Unresolved),
        };
    }
    if !matches!(item.kind(sema.db), MacroKind::Declarative)
        || sema.scope(call.syntax()).ok_or(Reason::Unresolved)?.krate() != krate
    {
        return Err(Reason::Unresolved);
    }
    let expansion = sema
        .expand_macro_call(&call)
        .ok_or(Reason::Unresolved)?
        .value;
    if expansion.descendants().any(|n| {
        ast::ContinueExpr::can_cast(n.kind())
            || ast::BreakExpr::can_cast(n.kind())
            || ast::MacroCall::can_cast(n.kind())
    }) {
        return Err(Reason::Unresolved);
    }
    let expr = expansion
        .descendants()
        .find_map(ast::Expr::cast)
        .ok_or(Reason::NoNode)?;
    let info = sema.type_of_expr(&expr).ok_or(Reason::UnknownType)?;
    if info.original.is_never() && expansion.text_range() == expr.syntax().text_range() {
        Ok(Answer::Holds(true))
    } else {
        Err(Reason::Unresolved)
    }
}
