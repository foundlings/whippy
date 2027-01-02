use ra_ap_syntax::{AstNode, SyntaxNode, ast};
use whippy_candidate::Candidate;
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::inline_modules",
    groups: &["clippy::restriction"],
    default: Level::Allow,
};

#[must_use]
pub fn check(node: &SyntaxNode) -> Option<Candidate> {
    let module = ast::Module::cast(node.clone())?;
    module.item_list()?;
    if has_conditional_ancestor(node) {
        return None;
    }
    Some(Candidate {
        lint: &LINT,
        range: crate::item_span(node)?,
        message: "inline module found",
    })
}

fn has_conditional_ancestor(node: &SyntaxNode) -> bool {
    node.ancestors().any(|ancestor| {
        ancestor
            .children()
            .filter_map(ast::Attr::cast)
            .any(|attribute| {
                matches!(
                    attribute.meta(),
                    Some(ast::Meta::CfgMeta(_) | ast::Meta::CfgAttrMeta(_))
                )
            })
    })
}

#[cfg(test)]
#[path = "tests/inline_modules.rs"]
mod tests;
