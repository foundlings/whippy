use ra_ap_syntax::{
    AstNode, SyntaxNode,
    ast::{self, HasVisibility},
};
use whippy_candidate::Candidate;
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::pub_use",
    groups: &["clippy::restriction"],
    default: Level::Allow,
};

#[must_use]
pub fn check(node: &SyntaxNode) -> Option<Candidate> {
    let import = ast::Use::cast(node.clone())?;
    let visibility = import.visibility()?;
    visibility.pub_token()?;
    if visibility.visibility_inner().is_some() {
        return None;
    }
    Some(Candidate {
        lint: &LINT,
        range: crate::item_span(node)?,
        message: "using `pub use`",
    })
}

#[cfg(test)]
#[path = "tests/pub_use.rs"]
mod tests;
