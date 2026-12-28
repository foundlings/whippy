pub static LINT: whippy_levels::Lint<'static> = whippy_levels::Lint {
    name: "clippy::vec_resize_to_zero",
    groups: &["clippy::correctness", "clippy::all", "clippy::default"],
    default: whippy_levels::Level::Deny,
};

#[cfg(test)]
#[path = "tests/vec_resize_to_zero.rs"]
mod tests;

use crate::vector::{Required, Site, integer_literal, unparen, zero};
use ra_ap_syntax::{
    AstNode,
    ast::{HasArgList, MethodCallExpr},
};
use whippy_evidence::Want;

#[must_use]
pub fn lower(call: &MethodCallExpr) -> Option<Site> {
    if call.name_ref()?.text() != "resize" {
        return None;
    }
    let list = call.arg_list()?;
    let mut args = list.args();
    if !zero(&unparen(args.next()?)?)
        || integer_literal(&unparen(args.next()?)?).is_none()
        || args.next().is_some()
    {
        return None;
    }
    let range = call.syntax().text_range();
    let mut site = Site::new(&LINT, range, "emptying a vector with `resize`");
    site.require(range, Want::Definition, Required::InherentVec);
    Some(site)
}
