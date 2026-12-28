use crate::option_transform::{Container, Proof, Site, pair, path};
use ra_ap_syntax::{AstNode, ast};
use whippy_evidence::StandardItem;

pub static LINT: whippy_levels::Lint<'static> = whippy_levels::Lint {
    name: "clippy::option_map_or_none",
    groups: &["clippy::all", "clippy::style", "clippy::default"],
    default: whippy_levels::Level::Warn,
};

#[must_use]
pub fn lower(call: &ast::MethodCallExpr) -> Option<Site> {
    if call.name_ref()?.text() != "map_or" {
        return None;
    }
    let (fallback, _) = pair(call)?;
    Some(Site::new(
        call.syntax(),
        &LINT,
        "called map_or with None on an Option",
        [
            Proof::method(call, Container::Option),
            Proof::unadjusted(&call.receiver()?, Container::Option),
            Proof::item(&path(fallback)?, StandardItem::OptionNone),
        ],
    ))
}

#[cfg(test)]
#[path = "tests/option_map_or_none.rs"]
mod tests;
