use ra_ap_syntax::ast::HasArgList as _;
use super::{Questions, Site, asked, builtin_type};
use ra_ap_syntax::{AstNode, ast};
use whippy_evidence::{Facts, Definition, Origin, Owner, Want};
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::path_ends_with_ext",
    groups: &["clippy::suspicious", "clippy::all", "clippy::default"],
    default: Level::Warn,
};
const ALLOWED_DOTFILES: &[&str] = &[
    "git", "svn", "gem", "npm", "vim", "env", "rnd", "ssh", "vnc", "smb", "nvm", "bin",
];

pub fn lower(node: &ra_ap_syntax::SyntaxNode) -> Option<Site> {
    let call = ast::MethodCallExpr::cast(node.clone())?;
    if call.name_ref()?.text() != "ends_with" {
        return None;
    }
    let argument = call.arg_list()?.args().next()?;
    let ast::Expr::Literal(literal) = argument else {
        return None;
    };
    let ast::LiteralKind::String(text) = literal.kind() else {
        return None;
    };
    let Ok(text) = text.value() else {
        return None;
    };
    let extension = text.strip_prefix('.')?;
    if !(1..=3).contains(&extension.len())
        || !extension.chars().all(char::is_alphanumeric)
        || ALLOWED_DOTFILES.contains(&extension)
    {
        return None;
    }
    let range = call.syntax().text_range();
    Some(Site::new(
        &LINT,
        range,
        "this looks like a failed attempt at checking for the file extension",
        Questions {
            definition: Some(asked(range, Want::Definition)),
            receiver_type: Some(asked(call.receiver()?.syntax().text_range(), Want::Type)),
            result_type: None,
        },
        prove,
    ))
}

fn prove(facts: &Facts, asks: Questions) -> bool {
    asks.definition.is_some_and(|ask| matches!(facts.definition(ask.span), Some(Definition::Method { owner: Owner::Inherent { origin: Origin::Builtin, path }, name }) if path == "path::Path" && name == "ends_with"))
        && asks.receiver_type.is_some_and(|ask| builtin_type(facts.type_of(ask.span), "path::Path"))
}

#[cfg(test)]
#[path = "tests/path_ends_with_ext.rs"]
mod tests;
