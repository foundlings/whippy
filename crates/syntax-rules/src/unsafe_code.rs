use ra_ap_syntax::{SyntaxNode, SyntaxKind};
use whippy_levels::{Level, Lint};
use whippy_candidate::Candidate;

pub static LINT: Lint<'static> = Lint {
    name: "unsafe_code",
    groups: &[],
    default: Level::Allow,
};

#[must_use]
pub fn check(node: &SyntaxNode) -> Option<Candidate> {
    use SyntaxKind::{FN, IMPL, TRAIT, BLOCK_EXPR, EXTERN_BLOCK, EXTERN_ITEM_LIST, UNSAFE_KW};
    #[expect(
        clippy::wildcard_enum_match_arm,
        reason = "only declaration and block syntax kinds can qualify"
    )]
    let message = match node.kind() {
        FN if node
            .parent()
            .is_some_and(|owner| owner.kind() == EXTERN_ITEM_LIST) =>
        {
            return None;
        },
        FN => "declaration of an unsafe function",
        IMPL => "implementation of an unsafe trait",
        TRAIT => "declaration of an unsafe trait",
        BLOCK_EXPR => "usage of an unsafe block",
        EXTERN_BLOCK => "usage of an unsafe extern block",
        _ => return None,
    };
    if !node
        .children_with_tokens()
        .any(|element| element.kind() == UNSAFE_KW)
    {
        return None;
    }
    Some(Candidate {
        lint: &LINT,
        range: crate::item_span(node)?,
        message,
    })
}

#[cfg(test)]
#[path = "tests/unsafe_code.rs"]
mod tests;
