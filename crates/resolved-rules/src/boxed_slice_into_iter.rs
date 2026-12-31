//! Warn about written owned iteration that changes with the Rust edition.
use crate::iterator_map_site::Site;
use ra_ap_syntax::{AstNode, ast};
use whippy_evidence::IteratorMap;
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "boxed_slice_into_iter",
    groups: &["rust_2024_compatibility"],
    default: Level::Warn,
};

#[must_use]
pub fn lower(call: &ast::MethodCallExpr) -> Option<Site> {
    let name = call.name_ref()?;
    (name.text() == "into_iter").then(|| {
        Site::new(
            call.syntax().text_range(),
            name.syntax().text_range(),
            IteratorMap::ShadowedBoxedSliceIntoIter,
            &LINT,
            "`into_iter` on a boxed slice in an earlier edition iterates by reference",
        )
    })
}

#[cfg(test)]
#[path = "tests/boxed_slice_into_iter.rs"]
mod tests;
