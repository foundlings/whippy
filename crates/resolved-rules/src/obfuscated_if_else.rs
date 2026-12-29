use crate::option_transform::{Container, Proof, Site};
use ra_ap_syntax::{AstNode, ast};

pub static LINT: whippy_levels::Lint<'static> = whippy_levels::Lint {
    name: "clippy::obfuscated_if_else",
    groups: &["clippy::all", "clippy::style", "clippy::default"],
    default: whippy_levels::Level::Warn,
};

#[must_use]
pub fn lower(call: &ast::MethodCallExpr) -> Option<Site> {
    if !matches!(
        call.name_ref()?.text(),
        "unwrap_or" | "unwrap_or_else" | "unwrap_or_default"
    ) {
        return None;
    }
    let ast::Expr::MethodCallExpr(then) = call.receiver()? else {
        return None;
    };
    if !matches!(then.name_ref()?.text(), "then" | "then_some") {
        return None;
    }
    let receiver = then.receiver()?;
    let ast::Expr::Literal(literal) = receiver else {
        return None;
    };
    if !matches!(
        literal.syntax().text().to_string().as_str(),
        "true" | "false"
    ) {
        return None;
    }
    let unwrap_method = match call.name_ref()?.text() {
        "unwrap_or" => "unwrap_or",
        "unwrap_or_else" => "unwrap_or_else",
        "unwrap_or_default" => "unwrap_or_default",
        _ => return None,
    };
    Some(Site::new(
        call.syntax(),
        &LINT,
        "this method chain can be written more clearly with `if .. else ..`",
        [Proof::named_method(call, Container::Option, unwrap_method)],
    ))
}

#[cfg(test)]
#[path = "tests/obfuscated_if_else.rs"]
mod tests;
