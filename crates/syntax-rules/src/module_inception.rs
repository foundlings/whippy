use ra_ap_syntax::{
    AstNode, SyntaxNode,
    ast::{self, HasName},
};
use whippy_candidate::Candidate;
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::module_inception",
    groups: &["clippy::style", "clippy::all"],
    default: Level::Warn,
};

#[must_use]
pub fn check(node: &SyntaxNode) -> Option<Candidate> {
    let nested = ast::Module::cast(node.clone())?;
    let parent = ast::ItemList::cast(node.parent()?)?.syntax().parent()?;
    let parent = ast::Module::cast(parent)?;
    let nested_name = nested.name()?;
    let parent_name = parent.name()?;
    let name = nested_name.text();
    let containing_name = parent_name.text();
    if identifier(name) != identifier(containing_name) {
        return None;
    }
    Some(Candidate {
        lint: &LINT,
        range: crate::item_span(node)?,
        message: "module has the same name as its containing module",
    })
}

fn identifier(name: &str) -> &str {
    name.strip_prefix("r#").unwrap_or(name)
}

#[cfg(test)]
#[path = "tests/module_inception.rs"]
mod tests;
