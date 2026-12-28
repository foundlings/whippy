//! Written token data shared by literal spelling checks.
use ra_ap_syntax::{AstNode, SyntaxKind, SyntaxNode, SyntaxToken, ast};

#[must_use]
pub fn token(node: &SyntaxNode) -> Option<SyntaxToken> {
    let literal = ast::Literal::cast(node.clone())?;
    literal
        .syntax()
        .children_with_tokens()
        .filter_map(ra_ap_syntax::NodeOrToken::into_token)
        .find(|token| {
            matches!(
                token.kind(),
                SyntaxKind::STRING
                    | SyntaxKind::BYTE_STRING
                    | SyntaxKind::C_STRING
                    | SyntaxKind::CHAR
                    | SyntaxKind::BYTE
            )
        })
}

/// Parentheses erased by expression lowering still contribute to the diagnostic span.
pub(crate) fn grouped(node: &SyntaxNode) -> SyntaxNode {
    node.ancestors()
        .skip(1)
        .take_while(|parent| ast::ParenExpr::can_cast(parent.kind()))
        .last()
        .unwrap_or_else(|| node.clone())
}

#[derive(Clone, Copy)]
pub(crate) struct Raw<'a> {
    pub(crate) content: &'a str,
    pub(crate) hashes: usize,
}

impl<'a> Raw<'a> {
    pub(crate) fn from_token(token: &'a SyntaxToken) -> Option<Self> {
        let prefix = if token.kind() == SyntaxKind::STRING {
            "r"
        } else if token.kind() == SyntaxKind::BYTE_STRING {
            "br"
        } else if token.kind() == SyntaxKind::C_STRING {
            "cr"
        } else {
            return None;
        };
        let source = token.text().strip_prefix(prefix)?;
        let (prefix, remainder) = source.split_once('"')?;
        let (content, suffix) = remainder.rsplit_once('"')?;
        if prefix != suffix || !prefix.bytes().all(|byte| byte == b'#') {
            return None;
        }
        Some(Self {
            content,
            hashes: prefix.len(),
        })
    }

    pub(crate) fn needs_raw(self) -> bool {
        self.content.contains(['"', '\\'])
    }
}
