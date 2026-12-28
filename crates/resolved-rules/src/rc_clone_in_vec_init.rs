pub static LINT: whippy_levels::Lint<'static> = whippy_levels::Lint {
    name: "clippy::rc_clone_in_vec_init",
    groups: &["clippy::suspicious", "clippy::all", "clippy::default"],
    default: whippy_levels::Level::Warn,
};

#[cfg(test)]
#[path = "tests/rc_clone_in_vec_init.rs"]
mod tests;

use crate::vector::{Site, repeated_call, vec_macro};
use ra_ap_syntax::{SyntaxNode, ast::MacroCall};
use whippy_evidence::Want;

#[must_use]
pub fn lower(node: &SyntaxNode) -> Option<Site> {
    let call: MacroCall = vec_macro(node)?;
    if !repeated_call(&call, |_| true) {
        return None;
    }
    let range = node.text_range();
    let mut site = Site::new(
        &LINT,
        range,
        "initializing a reference-counted pointer in `vec![elem; len]`",
    );
    site.boolean(range, Want::RepeatedReferenceCounted);
    Some(site)
}
