//! Calling standard ToOwned on Cow clones the wrapper, even through an alias.
use ra_ap_syntax::{
    AstNode, SyntaxNode,
    ast::{self, HasArgList},
};
use whippy_evidence::CloneEffect;
use whippy_levels::{Level, Lint};

use crate::ownership_site::Site;

pub static LINT: Lint<'static> = Lint {
    name: "clippy::suspicious_to_owned",
    groups: &["clippy::all", "clippy::default", "clippy::suspicious"],
    default: Level::Warn,
};

#[must_use]
pub fn lower(node: &SyntaxNode) -> Option<Site> {
    let call = ast::MethodCallExpr::cast(node.clone())?;
    if call.name_ref()?.text() != "to_owned" || call.arg_list()?.args().next().is_some() {
        return None;
    }
    Some(Site::conversion(
        node,
        &LINT,
        CloneEffect::ClonesCow,
        "this `to_owned` call clones the `Cow` itself and does not make its contents owned",
    ))
}

#[cfg(test)]
#[path = "tests/suspicious_to_owned.rs"]
mod tests;
