use crate::option_transform::{Container, Proof, Site, closure, empty_blocks, pair, path};
use ra_ap_syntax::{AstNode, ast};
use whippy_evidence::StandardItem;

pub static LINT: whippy_levels::Lint<'static> = whippy_levels::Lint {
    name: "clippy::result_map_or_into_option",
    groups: &["clippy::all", "clippy::style", "clippy::default"],
    default: whippy_levels::Level::Warn,
};

#[must_use]
pub fn lower(call: &ast::MethodCallExpr) -> Option<Site> {
    let (fallback, mapping) = pair(call)?;
    let fallback = match call.name_ref()?.text() {
        "map_or" => fallback,
        "map_or_else" => empty_blocks(closure(fallback)?.1)?,
        _ => return None,
    };
    Some(Site::new(
        call.syntax(),
        &LINT,
        "called map_or or map_or_else to convert a Result to Option",
        [
            Proof::method(call, Container::Result),
            Proof::unadjusted(&call.receiver()?, Container::Result),
            Proof::item(&path(fallback)?, StandardItem::OptionNone),
            Proof::item(&path(mapping)?, StandardItem::OptionSome),
        ],
    ))
}

#[cfg(test)]
#[path = "tests/result_map_or_into_option.rs"]
mod tests;
