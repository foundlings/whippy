//! A whole slice can be bound without a rest pattern.
use ra_ap_syntax::{AstNode, SyntaxNode, ast};
use whippy_candidate::Candidate;
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::redundant_at_rest_pattern",
    groups: &["clippy::complexity", "clippy::all", "clippy::default"],
    default: Level::Warn,
};

#[must_use]
pub fn check(node: &SyntaxNode) -> Option<Candidate> {
    if !ast::SlicePat::can_cast(node.kind()) {
        return None;
    }
    let slice = ast::SlicePat::cast(node.clone())?;
    slice.r_brack_token()?;
    let mut components = slice.pats();
    let ast::Pat::IdentPat(binding) = components.next()? else {
        return None;
    };
    if components.next().is_some() || !matches!(binding.pat()?, ast::Pat::RestPat(_)) {
        return None;
    }
    Some(Candidate {
        lint: &LINT,
        range: node.text_range(),
        message: "using a rest pattern to bind an entire slice to a local",
    })
}

#[cfg(test)]
#[path = "tests/redundant_at_rest_pattern.rs"]
mod tests;
