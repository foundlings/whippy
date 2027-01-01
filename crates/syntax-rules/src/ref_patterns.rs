use ra_ap_syntax::{AstNode, SyntaxNode, ast::HasAttrs, ast};
use whippy_candidate::Candidate;
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::ref_patterns",
    groups: &["clippy::restriction"],
    default: Level::Allow,
};

#[must_use]
pub fn check(node: &SyntaxNode) -> Option<Candidate> {
    let binding = ast::IdentPat::cast(node.clone())?;
    if binding.ref_token().is_none() || binding.mut_token().is_some() {
        return None;
    }
    if node.ancestors().any(|ancestor| {
        ast::Impl::cast(ancestor.clone()).is_some_and(|implementation| {
            implementation
                .attrs()
                .any(|attribute| attribute.simple_name().as_deref() == Some("automatically_derived"))
        })
    }) {
        return None;
    }

    Some(Candidate {
        lint: &LINT,
        range: node.text_range(),
        message: "usage of ref pattern",
    })
}

#[cfg(test)]
#[path = "tests/ref_patterns.rs"]
mod tests;
