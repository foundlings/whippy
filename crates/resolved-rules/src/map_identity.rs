use crate::iterator_map_site::{Method, Site, identity_input};
use ra_ap_syntax::ast;
use whippy_evidence::IteratorMap;
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::map_identity",
    groups: &["clippy::all", "clippy::default", "clippy::complexity"],
    default: Level::Warn,
};

pub fn lower(call: &ast::MethodCallExpr) -> Option<Site> {
    let method = Method::named(call, "map")?;
    identity_input(method.argument()?)?;
    Some(Site::new(
        method.expression(),
        method.range(),
        IteratorMap::MapIdentity,
        &LINT,
        "unnecessary map of the identity function",
    ))
}

#[cfg(test)]
#[path = "tests/map_identity.rs"]
mod tests;
