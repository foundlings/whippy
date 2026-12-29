//! Resolve a directly written standard assertion with a single method condition.
use ra_ap_hir::Semantics;
use ra_ap_ide_db::RootDatabase;
use ra_ap_syntax::{
    ast::{self, HasArgList},
    AstNode, Edition, SyntaxToken, TextRange,
};
use whippy_evidence::Reason;

pub(crate) fn method(
    sema: &Semantics<'_, RootDatabase>,
    call: &ast::MacroCall,
) -> Result<Option<SyntaxToken>, Reason> {
    let item = sema.resolve_macro_call(call).ok_or(Reason::Unresolved)?;
    let krate = item.module(sema.db).krate(sema.db);
    if !krate.is_builtin(sema.db)
        || !krate
            .display_name(sema.db)
            .is_some_and(|name| name.canonical_name().as_str() == "core")
        || !matches!(item.name(sema.db).as_str(), "assert" | "debug_assert")
    {
        return Ok(None);
    }
    Ok(written_predicate(call))
}

fn written_predicate(call: &ast::MacroCall) -> Option<SyntaxToken> {
    let tree = call.token_tree()?;
    // The expression parser measures positions from its first token.
    // Keep trivia outside the slice so the mapped name lands on the caller's token.
    let delimiter = tree.syntax().last_token()?.text_range().start();
    let mut parts = tree
        .syntax()
        .children_with_tokens()
        .skip(1)
        .filter(|part| !part.kind().is_trivia() && part.text_range().end() <= delimiter);
    let first = parts.next()?;
    let start = first.text_range().start();
    let mut last = first;
    let mut end = start;
    for part in parts {
        end = last.text_range().end();
        last = part;
    }
    if !last.as_token().is_some_and(|token| token.text() == ",") {
        end = last.text_range().end();
    }
    let offset = tree.syntax().text_range().start();
    let input = tree
        .syntax()
        .text()
        .slice(TextRange::new(
            start.checked_sub(offset)?,
            end.checked_sub(offset)?,
        ))
        .to_string();
    let parsed = ast::Expr::parse(&input, Edition::Edition2024);
    if !parsed.errors().is_empty() {
        return None;
    }
    let condition = unwrap_parens(ast::Expr::cast(parsed.syntax_node())?)?;
    let condition = if let ast::Expr::PrefixExpr(prefix) = condition {
        if prefix.op_kind() != Some(ast::UnaryOp::Not) {
            return None;
        }
        unwrap_parens(prefix.expr()?)?
    } else {
        condition
    };
    let ast::Expr::MethodCallExpr(method) = condition else {
        return None;
    };
    let name = method.name_ref()?;
    if method.arg_list()?.args().next().is_some() {
        return None;
    }
    let name = name.syntax().text_range();
    let range = TextRange::new(
        name.start().checked_add(start)?,
        name.end().checked_add(start)?,
    );
    tree.syntax()
        .covering_element(range)
        .into_token()
        .filter(|token| token.text_range() == range)
}

fn unwrap_parens(mut expr: ast::Expr) -> Option<ast::Expr> {
    while let ast::Expr::ParenExpr(parens) = expr {
        expr = parens.expr()?;
    }
    Some(expr)
}
