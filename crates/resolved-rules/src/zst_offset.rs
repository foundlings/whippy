use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::zst_offset",
    groups: &["clippy::all", "clippy::default", "clippy::correctness"],
    default: Level::Deny,
};

pub const MESSAGE: &str = "offset calculation on zero-sized value";

use ra_ap_syntax::{AstNode, SyntaxNode, ast, ast::HasArgList};
use whippy_evidence::PointerCheck;
use crate::pointer_site::Site;

#[must_use]
pub fn lower(node: &SyntaxNode) -> Option<Site> {
    let call = ast::MethodCallExpr::cast(node.clone())?;
    let mut arguments = call.arg_list()?.args();
    (matches!(
        call.name_ref()?.text(),
        "add" | "sub" | "wrapping_add" | "wrapping_sub" | "offset" | "wrapping_offset"
    ) && arguments.next().is_some()
        && arguments.next().is_none())
    .then(|| Site::new(node, node, PointerCheck::ZeroSizedOffset, &LINT, MESSAGE))
}

#[path = "tests/zst_offset.rs"]
#[cfg(test)]
mod tests;
