//! Reserved root module names used by Cargo targets.
use ra_ap_syntax::SyntaxNode;
use whippy_candidate::Candidate;
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "special_module_name",
    groups: &[],
    default: Level::Warn,
};

#[must_use]
pub fn check(_node: &SyntaxNode) -> Option<Candidate> {
    None
}

#[cfg(test)]
#[path = "tests/special_module_name.rs"]
mod tests;
