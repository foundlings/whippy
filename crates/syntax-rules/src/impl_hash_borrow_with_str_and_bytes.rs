//! Hash implementations paired with both standard borrowed string views.
use ra_ap_syntax::{AstNode, SyntaxNode, ast};
use whippy_candidate::Candidate;
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::impl_hash_borrow_with_str_and_bytes",
    groups: &["clippy::correctness", "clippy::all"],
    default: Level::Deny,
};

#[must_use]
pub fn check(node: &SyntaxNode) -> Option<Candidate> {
    let implementation = ast::Impl::cast(node.clone())?;
    let trait_type = implementation.trait_()?;
    let trait_text = trait_type.syntax().text().to_string();
    let trait_text = trait_text.replace(' ', "");
    if !matches!(trait_text.as_str(), "std::hash::Hash" | "core::hash::Hash") {
        return None;
    }
    let self_type = implementation.self_ty()?.syntax().text().to_string();
    let root = node.ancestors().last()?;
    let mut borrow_str = false;
    let mut borrow_bytes = false;
    for other in root.descendants().filter_map(ast::Impl::cast) {
        if other
            .self_ty()
            .is_none_or(|ty| ty.syntax().text().to_string() != self_type)
        {
            continue;
        }
        let Some(trait_type) = other.trait_() else {
            continue;
        };
        let written = trait_type.syntax().text().to_string();
        let written = written.replace(' ', "");
        let Some(argument) = written
            .strip_prefix("std::borrow::Borrow<")
            .or_else(|| written.strip_prefix("core::borrow::Borrow<"))
            .and_then(|argument| argument.strip_suffix('>'))
        else {
            continue;
        };
        borrow_str |= argument == "str";
        borrow_bytes |= argument == "[u8]";
    }
    (borrow_str && borrow_bytes).then_some(Candidate {
        lint: &LINT,
        range: trait_type.syntax().text_range(),
        message: "Hash cannot preserve Borrow semantics for both str and byte slices",
    })
}

#[cfg(test)]
#[path = "tests/impl_hash_borrow_with_str_and_bytes.rs"]
mod tests;
