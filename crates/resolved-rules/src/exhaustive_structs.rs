use crate::exhaustive_items::Site;
use ra_ap_syntax::{AstNode, SyntaxNode, ast};
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::exhaustive_structs",
    groups: &["clippy::restriction"],
    default: Level::Allow,
};

#[must_use]
pub fn lower(node: &SyntaxNode) -> Option<Site> {
    let item = ast::Struct::cast(node.clone())?;
    Site::lower(item.syntax(), &LINT)
}
