//! Prove a narrow async debug-print use of a mutable primitive reference.
use ra_ap_hir::{ModuleDef, Semantics};
use ra_ap_ide_db::RootDatabase;
use ra_ap_syntax::{AstNode, SourceFile, SyntaxKind, ast};
use whippy_evidence::{Answer, Reason, Span};

type Sema<'db> = Semantics<'db, RootDatabase>;

pub fn of(sema: &Sema<'_>, source: &SourceFile, span: Span) -> Result<Answer, Reason> {
    let binding = crate::answer::node::<ast::IdentPat>(source, span).ok_or(Reason::NoNode)?;
    let local = sema.to_def(&binding).ok_or(Reason::Unresolved)?;
    let ty = local.ty(sema.db);
    let Some(inner) = ty.as_reference_inner() else { return Ok(Answer::Holds(false)); };
    if !ty.is_mutable_reference() || inner.to_string() != "i32" {
        return Ok(Answer::Holds(false));
    }
    let function = binding.syntax().ancestors().find_map(ast::Fn::cast).ok_or(Reason::NoNode)?;
    if function.async_token().is_none() || function.visibility().is_some() || function.unsafe_token().is_some() {
        return Ok(Answer::Holds(false));
    }
    let definition = sema.to_def(&function).ok_or(Reason::Unresolved)?;
    if crate::needless_pass_by_ref_mut::function_item_used(sema, source, ModuleDef::Function(definition))?
        || crate::needless_pass_by_ref_mut::function_used_outside_source(sema, source, definition) {
        return Ok(Answer::Holds(false));
    }
    let body = function.body().ok_or(Reason::NoNode)?;
    let mut statements = body.stmt_list().into_iter().flat_map(|list| list.statements());
    let Some(statement) = statements.next() else { return Ok(Answer::Holds(false)); };
    if statements.next().is_some() { return Ok(Answer::Holds(false)); }
    let Some(call) = statement.syntax().descendants().filter_map(ast::MacroCall::cast).next() else {
        return Ok(Answer::Holds(false));
    };
    let resolved = sema.resolve_macro_call(&call).ok_or(Reason::Unresolved)?;
    if !resolved.module(sema.db).krate(sema.db).is_builtin(sema.db) || resolved.name(sema.db).as_str() != "println" {
        return Ok(Answer::Holds(false));
    }
    let Some(tokens) = call.token_tree() else { return Ok(Answer::Holds(false)); };
    let token_text = tokens.syntax().text().to_string();
    let name = binding.name().ok_or(Reason::NoNode)?.text().to_string();
    if !token_text.trim().starts_with(&format!("(\"{{:?}}\", {name})")) {
        return Ok(Answer::Holds(false));
    }
    let identifiers = tokens.syntax().descendants_with_tokens().filter_map(ra_ap_syntax::NodeOrToken::into_token)
        .filter(|token| token.kind() == SyntaxKind::IDENT && token.text() == name).count();
    if identifiers != 1 { return Ok(Answer::Holds(false)); }
    let body_names = body.syntax().descendants_with_tokens().filter_map(ra_ap_syntax::NodeOrToken::into_token)
        .filter(|token| token.kind() == SyntaxKind::IDENT && token.text() == name).count();
    Ok(Answer::Holds(body_names == 1))
}
