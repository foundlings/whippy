use ra_ap_syntax::{AstNode, SyntaxKind, SyntaxNode, ast};
use whippy_candidate::Candidate;
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::unnecessary_safety_comment",
    groups: &["clippy::restriction"],
    default: Level::Allow,
};

#[derive(Clone, Copy)]
pub struct SafetyCommentSite {
    pub range: ra_ap_syntax::TextRange,
    pub message: &'static str,
}

impl SafetyCommentSite {
    #[must_use]
    pub fn lower(node: &SyntaxNode, source: &str) -> Option<Self> {
        let message = match node.kind() {
            SyntaxKind::CONST => "constant has unnecessary safety comment",
            SyntaxKind::STATIC => "static has unnecessary safety comment",
            SyntaxKind::STRUCT => "struct has unnecessary safety comment",
            SyntaxKind::ENUM => "enum has unnecessary safety comment",
            SyntaxKind::MODULE => "module has unnecessary safety comment",
            SyntaxKind::IMPL => "impl has unnecessary safety comment",
            SyntaxKind::LET_STMT if ast::LetStmt::cast(node.clone())?.initializer().is_some() => {
                "statement has unnecessary safety comment"
            },
            SyntaxKind::EXPR_STMT => "statement has unnecessary safety comment",
            kind if ast::Expr::can_cast(kind)
                && node
                    .parent()
                    .is_some_and(|parent| parent.kind() == SyntaxKind::STMT_LIST) =>
            {
                "expression has unnecessary safety comment"
            },
            _ => return None,
        };
        // Outer comments can belong to the item in the syntax tree. Rustc's
        // primary range starts after those comments and outer attributes.
        let expression = ast::ExprStmt::cast(node.clone()).and_then(|stmt| stmt.expr());
        let first = expression
            .as_ref()
            .map_or(node, AstNode::syntax)
            .children_with_tokens()
            .find(|part| !part.kind().is_trivia() && part.kind() != SyntaxKind::ATTR)?;
        let anchor = node
            .children_with_tokens()
            .find(|part| !part.kind().is_trivia())?;
        let token = match anchor {
            ra_ap_syntax::NodeOrToken::Node(child) => child.first_token()?,
            ra_ap_syntax::NodeOrToken::Token(token) => token,
        };
        let mut previous = token.prev_token();
        let mut found = false;
        while let Some(token) = previous {
            if !token.kind().is_trivia() {
                break;
            }
            if token.kind() == SyntaxKind::COMMENT
                && token.text().to_ascii_uppercase().contains("SAFETY:")
            {
                let prefix = source.get(..usize::from(token.text_range().start()))?;
                if prefix.rsplit('\n').next()?.trim().is_empty() && !token.text().starts_with("//!")
                {
                    found = true;
                    break;
                }
            }
            previous = token.prev_token();
        }
        if !found {
            return None;
        }
        if let Some(item) = ast::Impl::cast(node.clone())
            && (item.unsafe_token().is_some() || item.trait_().is_none())
        {
            return None;
        }
        if node.descendants().any(|child| {
            ast::MacroCall::can_cast(child.kind())
                || ast::BlockExpr::cast(child).is_some_and(|block| block.unsafe_token().is_some())
        }) {
            return None;
        }
        Some(Self {
            range: ra_ap_syntax::TextRange::new(
                first.text_range().start(),
                node.text_range().end(),
            ),
            message,
        })
    }
}
#[must_use]
pub fn check(site: SafetyCommentSite) -> Candidate {
    Candidate {
        lint: &LINT,
        range: site.range,
        message: site.message,
    }
}
#[cfg(test)]
#[path = "tests/unnecessary_safety_comment.rs"]
mod tests;
