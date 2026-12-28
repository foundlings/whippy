use crate::option_transform::{Proof, Site};
use ra_ap_syntax::{AstNode, SyntaxNode, ast, ast::HasName};
use whippy_evidence::StandardItem;
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::useless_asref",
    groups: &["clippy::complexity", "clippy::default"],
    default: Level::Warn,
};

#[must_use]
pub fn lower(node: &SyntaxNode) -> Option<Site> {
    let call = ast::MethodCallExpr::cast(node.clone())?;
    let name = call.name_ref()?.text();
    let (item, message) = match name {
        "as_ref" => (StandardItem::AsRef, "this call to `as_ref` does nothing"),
        "as_mut" => (StandardItem::AsMut, "this call to `as_mut` does nothing"),
        _ => return None,
    };
    if call.arg_list()?.args().next().is_some() {
        return None;
    }
    let receiver = call.receiver()?;
    Some(Site::new(
        node,
        &LINT,
        message,
        [
            Proof::standard(&call, item),
            Proof::same_reference_types(&receiver, &call),
        ],
    ))
}

#[cfg(test)]
#[path = "tests/useless_asref.rs"]
mod tests;
