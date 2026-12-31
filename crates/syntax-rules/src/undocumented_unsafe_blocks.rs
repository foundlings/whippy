use ra_ap_syntax::{AstNode, SyntaxKind, SyntaxNode, TextRange, ast};
use whippy_candidate::Candidate;
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::undocumented_unsafe_blocks",
    groups: &["clippy::restriction"],
    default: Level::Allow,
};

#[derive(Clone, Copy)]
pub struct UnsafeBlock {
    pub range: TextRange,
    pub has_preceding_safety_comment: bool,
}

impl UnsafeBlock {
    #[must_use]
    pub fn lower(node: &SyntaxNode, source: &str) -> Option<Self> {
        if node.kind() != SyntaxKind::BLOCK_EXPR {
            return None;
        }
        let unsafe_token = node
            .children_with_tokens()
            .filter_map(ra_ap_syntax::NodeOrToken::into_token)
            .find(|token| token.kind() == SyntaxKind::UNSAFE_KW)?;
        let offset: usize = unsafe_token.text_range().start().into();
        let prefix = source.get(..offset)?;
        // A comment may document the entire let statement on the following line.
        let prefix = if let Some(binding) = node.parent().and_then(ast::LetStmt::cast)
            && let Some(start) = binding
                .let_token()
                .map(|token| usize::from(token.text_range().start()))
            && !source.get(start..offset)?.contains('\n')
        {
            source.get(..start)?
        } else {
            prefix
        };
        let mut has_preceding_safety_comment = false;
        for line in prefix.lines().rev() {
            let comment = line.trim_start();
            if comment.is_empty() {
                continue;
            }
            if comment.starts_with("// SAFETY:") {
                has_preceding_safety_comment = true;
            }
            if !comment.starts_with("//") {
                break;
            }
        }
        Some(Self {
            range: node.text_range(),
            has_preceding_safety_comment,
        })
    }
}

#[must_use]
pub fn check(site: UnsafeBlock) -> Option<Candidate> {
    if site.has_preceding_safety_comment {
        return None;
    }
    Some(Candidate {
        lint: &LINT,
        range: site.range,
        message: "unsafe block missing a safety comment",
    })
}

#[cfg(test)]
#[path = "tests/undocumented_unsafe_blocks.rs"]
mod tests;
