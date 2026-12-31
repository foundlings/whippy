//! Warn about written owned iteration that changes with the Rust edition.
use crate::iterator_map_site::Site;
use ra_ap_syntax::{AstNode, ast};
use whippy_evidence::IteratorMap;
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "array_into_iter",
    groups: &["rust_2021_compatibility"],
    default: Level::Warn,
};

#[must_use]
pub fn lower(call: &ast::MethodCallExpr) -> Option<Site> {
    let name = call.name_ref()?;
    (name.text() == "into_iter").then(|| {
        Site::new(
            call.syntax().text_range(),
            name.syntax().text_range(),
            IteratorMap::ShadowedArrayIntoIter,
            &LINT,
            "`into_iter` on an array in an earlier edition iterates by reference",
        )
    })
}

#[cfg(test)]
#[path = "tests/array_into_iter.rs"]
mod tests;
