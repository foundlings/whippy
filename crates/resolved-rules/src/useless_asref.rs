use ra_ap_syntax::ast::HasArgList as _;
use crate::option_transform::{Proof, Site};
use ra_ap_syntax::{AstNode, SyntaxNode, ast};
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::useless_asref",
    groups: &["clippy::complexity", "clippy::default"],
    default: Level::Warn,
};

#[must_use]
pub fn lower(node: &SyntaxNode) -> Option<Site> {
    let call = ast::MethodCallExpr::cast(node.clone())?;
    let spelling = call.name_ref()?;
    let name = spelling.text();
    let message = match name {
        "as_ref" => "this call to `as_ref` does nothing",
        "as_mut" => "this call to `as_mut` does nothing",
        _ => return None,
    };
    if call.arg_list()?.args().next().is_some() {
        return None;
    }
    Some(Site::new(node, &LINT, message, []).with_alternatives(vec![
        Proof::useless_as_ref(&call),
        Proof::option_as_ref_clone(&call),
    ]))
}

#[cfg(test)]
#[path = "tests/useless_asref.rs"]
mod tests;
