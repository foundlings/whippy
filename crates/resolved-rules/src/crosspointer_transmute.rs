use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::crosspointer_transmute",
    groups: &["clippy::all", "clippy::default", "clippy::suspicious"],
    default: Level::Warn,
};

pub const MESSAGE: &str = "transmute between a raw pointer and its pointee type";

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
    .then(|| Site::new(node, node, PointerCheck::PointeeTransmute, &LINT, MESSAGE))
}

#[path = "tests/crosspointer_transmute.rs"]
#[cfg(test)]
mod tests;
