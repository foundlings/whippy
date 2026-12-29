use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::transmute_int_to_bool",
    groups: &["clippy::all", "clippy::default", "clippy::complexity"],
    default: Level::Warn,
};

pub const MESSAGE: &str = "transmutes an 8-bit integer into bool";

use ra_ap_syntax::{AstNode, SyntaxNode, ast, ast::HasArgList};
use whippy_evidence::PointerCheck;
use crate::pointer_site::{Site, call_name};

#[must_use]
pub fn lower(node: &SyntaxNode) -> Option<Site> {
    let call = ast::CallExpr::cast(node.clone())?;
    let mut arguments = call.arg_list()?.args();
    (call_name(&call)?.text() == "transmute"
        && arguments.next().is_some()
        && arguments.next().is_none())
    .then(|| Site::new(node, node, PointerCheck::TransmuteIntToBool, &LINT, MESSAGE))
}

#[path = "tests/transmute_int_to_bool.rs"]
#[cfg(test)]
mod tests;
