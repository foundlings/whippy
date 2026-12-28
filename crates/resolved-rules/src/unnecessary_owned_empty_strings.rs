use ra_ap_syntax::ast::HasArgList as _;
use crate::option_transform::{Proof, Site};
use ra_ap_syntax::{AstNode, SyntaxNode, ast};
use whippy_evidence::StandardItem;
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::unnecessary_owned_empty_strings",
    groups: &["clippy::default", "clippy::style"],
    default: Level::Warn,
};

#[must_use]
pub fn lower(node: &SyntaxNode) -> Option<Site> {
    let reference = ast::RefExpr::cast(node.clone())?;
    if reference.mut_token().is_some() {
        return None;
    }
    let ast::Expr::CallExpr(call) = reference.expr()? else {
        return None;
    };
    let path = ast::PathExpr::cast(call.expr()?.syntax().clone())?;
    let written = path.path()?.syntax().text().to_string();
    let arguments = call.arg_list()?;
    let mut args = arguments.args();
    let item = match written.as_str() {
        "String::new" if args.next().is_none() => StandardItem::StringNew,
        "String::from"
            if args
                .next()
                .is_some_and(|argument| argument.syntax().text().to_string() == "\"\"")
                && args.next().is_none() =>
        {
            StandardItem::StringFrom
        },
        _ => return None,
    };
    Some(Site::new(
        node,
        &LINT,
        "usage of an owned empty String for a function expecting a `&str` argument",
        [
            Proof::standard(&call, item),
            Proof::string_value(&call),
            Proof::string_slice(&reference),
        ],
    ))
}

#[cfg(test)]
#[path = "tests/unnecessary_owned_empty_strings.rs"]
mod tests;
