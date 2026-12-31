//! Omitted ABI strings on written extern declarations.
use ra_ap_syntax::{AstNode, SyntaxNode, ast};
use whippy_candidate::Candidate;
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "missing_abi",
    groups: &[],
    default: Level::Warn,
};

#[must_use]
pub fn check(node: &SyntaxNode) -> Option<Candidate> {
    if !ast::Abi::can_cast(node.kind()) {
        return None;
    }
    let abi = ast::Abi::cast(node.clone())?;
    if abi.string_token().is_some() {
        return None;
    }
    Some(Candidate {
        lint: &LINT,
        range: abi.extern_token()?.text_range(),
        message: "No declared ABI for extern declaration",
    })
}

#[cfg(test)]
#[path = "tests/missing_abi.rs"]
mod tests;
