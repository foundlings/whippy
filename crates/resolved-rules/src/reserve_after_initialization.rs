pub static LINT: whippy_levels::Lint<'static> = whippy_levels::Lint {
    name: "clippy::reserve_after_initialization",
    groups: &["clippy::complexity", "clippy::all", "clippy::default"],
    default: whippy_levels::Level::Warn,
};

#[cfg(test)]
#[path = "tests/reserve_after_initialization.rs"]
mod tests;

use crate::vector::{Creation, Initialization, Required, Site};
use ra_ap_syntax::{AstNode, ast::HasArgList};
use whippy_evidence::Want;

#[must_use]
pub fn lower(init: &Initialization) -> Option<Site> {
    if matches!(init.creation, Creation::Capacity(_)) {
        return None;
    }
    let call = init.call_on_binding(init.following().next()?, "reserve")?;
    if call.arg_list()?.args().count() != 1 {
        return None;
    }
    let mut site = Site::new(
        &LINT,
        init.range,
        "call to `reserve` immediately after creation",
    );
    init.confirm(&mut site);
    site.require(
        call.syntax().text_range(),
        Want::Definition,
        Required::InherentVec,
    );
    Some(site)
}
