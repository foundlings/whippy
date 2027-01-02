//! Prove a narrow async debug-print use of a mutable primitive reference.
use ra_ap_hir::{ModuleDef, Semantics};
use ra_ap_ide_db::RootDatabase;
use ra_ap_syntax::{AstNode, SourceFile, SyntaxKind, ast, ast::HasVisibility};
use whippy_evidence::{Answer, Reason, Span};

type Sema<'db> = Semantics<'db, RootDatabase>;

pub fn of(sema: &Sema<'_>, source: &SourceFile, span: Span) -> Result<Answer, Reason> {
    let binding = crate::answer::node::<ast::IdentPat>(source, span).ok_or(Reason::NoNode)?;
    let local = sema.to_def(&binding).ok_or(Reason::Unresolved)?;
    let ty = local.ty(sema.db);
    let Some(inner) = ty.as_reference_inner() else {
        return Ok(Answer::Holds(false));
    };
    if !ty.is_mutable_reference() || inner.as_builtin() != Some(ra_ap_hir::BuiltinType::i32()) {
        return Ok(Answer::Holds(false));
    }
    let function = binding
        .syntax()
        .ancestors()
        .find_map(ast::Fn::cast)
        .ok_or(Reason::NoNode)?;
    if function.async_token().is_none()
        || function.visibility().is_some()
        || function.unsafe_token().is_some()
    {
        return Ok(Answer::Holds(false));
    }
    let definition = sema.to_def(&function).ok_or(Reason::Unresolved)?;
    if crate::needless_pass_by_ref_mut::function_item_used(
        sema,
        source,
        ModuleDef::Function(definition),
    )? || crate::needless_pass_by_ref_mut::function_used_outside_source(sema, source, definition)
    {
        return Ok(Answer::Holds(false));
    }
    let body = function.body().ok_or(Reason::NoNode)?;
    let mut statements = body
        .stmt_list()
        .into_iter()
        .flat_map(|list| list.statements());
    let Some(statement) = statements.next() else {
        return Ok(Answer::Holds(false));
    };
    if statements.next().is_some() {
        return Ok(Answer::Holds(false));
    }
    let call = match statement {
        ast::Stmt::ExprStmt(stmt) => match stmt.expr() {
            Some(ast::Expr::MacroExpr(expr)) => expr.macro_call().ok_or(Reason::NoNode)?,
            _ => return Ok(Answer::Holds(false)),
        },
        ast::Stmt::Item(ast::Item::MacroCall(call)) => call,
        _ => return Ok(Answer::Holds(false)),
    };
    let resolved = sema.resolve_macro_call(&call).ok_or(Reason::Unresolved)?;
    if !resolved.module(sema.db).krate(sema.db).is_builtin(sema.db)
        || resolved.name(sema.db).as_str() != "println"
    {
        return Ok(Answer::Holds(false));
    }
    let Some(tokens) = call.token_tree() else {
        return Ok(Answer::Holds(false));
    };
    let mut parts = tokens
        .syntax()
        .children_with_tokens()
        .filter(|part| !part.kind().is_trivia());
    let direct = parts
        .next()
        .is_some_and(|t| t.kind() == SyntaxKind::L_PAREN)
        && parts.next().is_some_and(|t| t.to_string() == r#""{:?}""#)
        && parts.next().is_some_and(|t| t.kind() == SyntaxKind::COMMA)
        && parts.next().is_some_and(|t| t.kind() == SyntaxKind::IDENT)
        && parts
            .next()
            .is_some_and(|t| t.kind() == SyntaxKind::R_PAREN)
        && parts.next().is_none();
    Ok(Answer::Holds(direct))
}
