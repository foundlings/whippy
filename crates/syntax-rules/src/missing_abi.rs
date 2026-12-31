//! Omitted ABI strings on written extern declarations.
use ra_ap_syntax::{AstNode, SyntaxNode, SyntaxToken, ast};
use whippy_candidate::Candidate;
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "missing_abi",
    groups: &[],
    default: Level::Warn,
};

#[must_use]
pub fn collect(file: &SyntaxNode) -> Vec<Candidate> {
    let mut candidates = Vec::new();
    for function in file.descendants().filter_map(ast::Fn::cast) {
        if let Some(extern_token) = omitted_abi(function.abi()) {
            candidates.push(candidate(extern_token));
        }
    }
    for function_pointer in file.descendants().filter_map(ast::FnPtrType::cast) {
        if let Some(extern_token) = omitted_abi(function_pointer.abi()) {
            candidates.push(candidate(extern_token));
        }
    }
    for block in file.descendants().filter_map(ast::ExternBlock::cast) {
        if let Some(extern_token) = omitted_abi(block.abi()) {
            candidates.push(candidate(extern_token));
        }
    }
    candidates
}

fn omitted_abi(abi: Option<ast::Abi>) -> Option<SyntaxToken> {
    let abi = abi?;
    abi.string_token().is_none().then(|| abi.extern_token()).flatten()
}

fn candidate(extern_token: SyntaxToken) -> Candidate {
    Candidate {
        lint: &LINT,
        range: extern_token.text_range(),
        message: "No declared ABI for extern declaration",
    }
}

#[cfg(test)]
#[path = "tests/missing_abi.rs"]
mod tests;
