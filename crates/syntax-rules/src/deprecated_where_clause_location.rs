//! A leading where clause on a written associated type definition is deprecated.
use ra_ap_syntax::SyntaxNode;
use whippy_candidate::Candidate;
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "deprecated_where_clause_location",
    groups: &[],
    default: Level::Warn,
};

#[must_use]
pub fn check(_node: &SyntaxNode) -> Option<Candidate> {
    None
}

#[cfg(test)]
#[path = "tests/deprecated_where_clause_location.rs"]
mod tests;
