use crate::extraction::Site;
use ra_ap_syntax::ast::HasArgList;
use ra_ap_syntax::{AstNode, Edition, TextRange, ast};
use whippy_evidence::Want;

#[must_use]
pub fn lower(call: &ast::MacroCall) -> Option<Site> {
    let tree = call.token_tree()?;
    let first = tree
        .syntax()
        .children_with_tokens()
        .skip(1)
        .find(|part| !part.kind().is_trivia())?
        .into_token()?;
    if first.text() != "option_env" {
        return None;
    }
    let text = tree.syntax().text().to_string();
    let inner = text.get(1..text.len().checked_sub(1)?)?;
    if inner.trim().is_empty() {
        return None;
    }
    let parsed = ast::Expr::parse(inner, Edition::Edition2024);
    if !parsed.errors().is_empty() {
        return None;
    }
    let ast::Expr::MethodCallExpr(method) = ast::Expr::cast(parsed.syntax_node())? else {
        return None;
    };
    let reference = method.name_ref()?;
    let name = reference.text();
    if !matches!(name, "unwrap" | "expect")
        || method.arg_list()?.args().count() != if name == "expect" { 1 } else { 0 }
    {
        return None;
    }
    let ast::Expr::MacroExpr(receiver) = method.receiver()? else {
        return None;
    };
    let option_env = receiver.macro_call()?;
    if option_env.path()?.as_single_name_ref()?.text() != "option_env" {
        return None;
    }
    let start = first.text_range().start();
    let end = tree.syntax().first_token()?.text_range().end()
        + method.arg_list()?.r_paren_token()?.text_range().end();
    Some(Site::macro_argument(
        call.syntax(),
        TextRange::new(start, end),
        &crate::option_env_unwrap::LINT,
        Want::BuiltinOptionEnv,
        crate::option_env_unwrap::MESSAGE,
    ))
}

#[cfg(test)]
#[path = "tests/option_env_forward.rs"]
mod tests;
