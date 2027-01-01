use ra_ap_syntax::SyntaxNode;
use whippy_candidate::Candidate;
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::single_char_lifetime_names",
    groups: &["clippy::restriction"],
    default: Level::Allow,
};

pub fn check(_node: &SyntaxNode, _candidates: &mut Vec<Candidate>) {}

#[cfg(test)]
#[path = "tests/single_char_lifetime_names.rs"]
mod tests;
