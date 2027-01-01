use ra_ap_syntax::{AstNode, SyntaxNode, ast};
use whippy_candidate::Candidate;
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::empty_enums",
    groups: &["clippy::nursery"],
    default: Level::Allow,
};

#[must_use]
pub fn check(node: &SyntaxNode) -> Option<Candidate> {
    let item = ast::Enum::cast(node.clone())?;
    if has_conditional_attribute(node) {
        return None;
    }
    let list = item.variant_list()?;
    if list.variants().next().is_some() {
        return None;
    }
    Some(Candidate {
        lint: &LINT,
        range: crate::item_span(node)?,
        message: "enum with no variants",
    })
}

fn has_conditional_attribute(node: &SyntaxNode) -> bool {
    node.children()
        .filter_map(ast::Attr::cast)
        .any(|attribute| {
            matches!(
                attribute.meta(),
                Some(ast::Meta::CfgMeta(_) | ast::Meta::CfgAttrMeta(_))
            )
        })
}

#[cfg(test)]
#[path = "tests/empty_enums.rs"]
mod tests;
