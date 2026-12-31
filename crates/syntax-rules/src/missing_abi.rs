//! Omitted ABI strings on written extern declarations.
use ra_ap_syntax::SyntaxNode;
use whippy_candidate::Candidate;
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "missing_abi",
    groups: &[],
    default: Level::Warn,
};

#[must_use]
pub fn collect(_file: &SyntaxNode) -> Vec<Candidate> {
    Vec::new()
}

#[cfg(test)]
#[path = "tests/missing_abi.rs"]
mod tests;
