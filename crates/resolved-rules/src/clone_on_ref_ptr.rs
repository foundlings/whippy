use crate::ownership_site::{Site, grouped};
use ra_ap_syntax::{AstNode, SyntaxNode, ast, ast::HasArgList};
use whippy_evidence::Want;
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::clone_on_ref_ptr",
    groups: &["clippy::restriction"],
    default: Level::Allow,
};

#[must_use]
pub fn lower(node: &SyntaxNode) -> Option<Site> {
    let call = ast::MethodCallExpr::cast(node.clone())?;
    if call.name_ref()?.text() != "clone" || call.arg_list()?.args().next().is_some() {
        return None;
    }
    Some(Site::new(
        node,
        &grouped(node),
        &LINT,
        Want::CloneOnRefPtr,
        "using `.clone()` on a ref-counted pointer",
    ))
}

#[cfg(test)]
#[path = "tests/clone_on_ref_ptr.rs"]
mod tests;
