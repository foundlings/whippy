use crate::option_transform::{Container, Proof, Site, closure, empty_blocks, forwards, pair};
use ra_ap_syntax::{AstNode, ast};
use whippy_evidence::StandardItem;

pub static LINT: whippy_levels::Lint<'static> = whippy_levels::Lint {
    name: "clippy::map_or_identity",
    groups: &["clippy::all", "clippy::complexity", "clippy::default"],
    default: whippy_levels::Level::Warn,
};

#[must_use]
pub fn lower(call: &ast::MethodCallExpr) -> Option<Site> {
    if call.name_ref()?.text() != "map_or" {
        return None;
    }
    let (_, mapping) = pair(call)?;
    let mut proof = vec![Proof::method(call, Container::OptionOrResult)];
    if let ast::Expr::PathExpr(path) = mapping {
        proof.push(Proof::item(&path, StandardItem::Identity));
    } else {
        let (parameter, body) = closure(mapping)?;
        let output = empty_blocks(body.clone())?;
        proof.push(Proof::unchanged(&output));
        if output.syntax() != body.syntax() {
            proof.push(Proof::unchanged(&body));
        }
        forwards(parameter, output)?;
    }
    Some(Site::new(
        call.syntax(),
        &LINT,
        "expression can be simplified using unwrap_or",
        proof,
    ))
}

#[cfg(test)]
#[path = "tests/map_or_identity.rs"]
mod tests;
