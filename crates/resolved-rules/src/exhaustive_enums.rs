use crate::exhaustive_items::Site;
use ra_ap_syntax::{AstNode, SyntaxNode, ast};
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::exhaustive_enums",
    groups: &["clippy::restriction"],
    default: Level::Allow,
};

#[must_use]
pub fn lower(node: &SyntaxNode) -> Option<Site> {
    let item = ast::Enum::cast(node.clone())?;
    Site::exported_candidate(&item, &LINT, "exported enums should not be exhaustive")
}
