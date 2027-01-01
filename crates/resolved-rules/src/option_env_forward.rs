use crate::extraction::Site;
use ra_ap_syntax::{AstNode, Edition, TextRange, ast};
use whippy_evidence::Want;

#[must_use]
pub fn lower(call: &ast::MacroCall) -> Option<Site> {
    let tree = call.token_tree()?;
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
    let name = method.name_ref()?.text();
    if !matches!(name, "unwrap" | "expect")
        || method.arg_list()?.args().count() != if name == "expect" { 1 } else { 0 } {
        return None;
    }
    let ast::Expr::MacroExpr(receiver) = method.receiver()? else {
        return None;
    };
    let option_env = receiver.macro_call()?;
    if option_env.path()?.as_single_name_ref()?.text() != "option_env" {
        return None;
    }
    let offset = tree.syntax().text_range().start() + 1.into();
    let name_range = method.name_ref()?.syntax().text_range();
    let start = offset + name_range.start();
    let end = offset + method.syntax().text_range().end();
    Some(Site::macro_argument(
        call.syntax(),
        TextRange::new(start, end),
        &crate::option_env_unwrap::LINT,
        Want::BuiltinOptionEnv,
        "the environment variable was optional at compile time and may be missing",
    ))
}

#[cfg(test)]
#[path = "tests/option_env_forward.rs"]
mod tests;
