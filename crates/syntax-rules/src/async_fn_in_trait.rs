//! Written async declarations in explicitly reachable public traits.
use ra_ap_syntax::SyntaxNode;
use whippy_candidate::Candidate;
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "async_fn_in_trait",
    groups: &[],
    default: Level::Warn,
};

#[must_use]
pub fn collect(_file: &SyntaxNode) -> Vec<Candidate> {
    Vec::new()
}

#[cfg(test)]
#[path = "tests/async_fn_in_trait.rs"]
mod tests;
