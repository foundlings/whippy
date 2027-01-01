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
        if node.kind() == SyntaxKind::MACRO_CALL
            || node.descendants().any(|child| child.kind() == SyntaxKind::MACRO_CALL)
        {
            return None;
        }
        let message = match node.kind() {
            SyntaxKind::CONST => "constant has unnecessary safety comment",
            SyntaxKind::STATIC => "static has unnecessary safety comment",
            SyntaxKind::STRUCT => "struct has unnecessary safety comment",
            SyntaxKind::ENUM => "enum has unnecessary safety comment",
            SyntaxKind::MODULE => "module has unnecessary safety comment",
            SyntaxKind::FN => "function has unnecessary safety comment",
            SyntaxKind::TRAIT => "trait has unnecessary safety comment",
            SyntaxKind::TYPE_ALIAS => "type alias has unnecessary safety comment",
            SyntaxKind::UNION => "union has unnecessary safety comment",
            SyntaxKind::IMPL => {
                let text = node.text().to_string();
                if !text.contains(" for ") || text.contains("unsafe impl") {
                    return None;
                }
                "impl has unnecessary safety comment"
            }
            SyntaxKind::LET_STMT | SyntaxKind::EXPR_STMT => {
                "statement has unnecessary safety comment"
            }
            _ if ra_ap_syntax::ast::Expr::can_cast(node.kind())
                && node.parent().is_some_and(|parent| parent.kind() == SyntaxKind::STMT_LIST) =>
            {
                "expression has unnecessary safety comment"
            }
            _ => return None,
        };
        if node.kind() == SyntaxKind::CONST || node.kind() == SyntaxKind::STATIC {
            let initializer_is_unsafe_block = node.descendants().any(|child| {
                child.kind() == SyntaxKind::UNSAFE_EXPR
                    && child.parent().is_some_and(|parent| parent.kind() == SyntaxKind::BLOCK_EXPR)
            });
            if initializer_is_unsafe_block {
                return None;
            }
        }
        let contains_unsafe = node.descendants().any(|child| child.kind() == SyntaxKind::UNSAFE_EXPR);
        let inside_unsafe = node.ancestors().any(|parent| parent.kind() == SyntaxKind::UNSAFE_EXPR);
        if contains_unsafe || inside_unsafe {
            return None;
        }
        if std::iter::once(node.clone()).chain(node.ancestors()).any(|ancestor| {
            ancestor.children().filter_map(ast::Attr::cast).any(|attribute| {
                attribute.syntax().text().to_string().contains("allow(clippy::unnecessary_safety_comment)")
            })
        }) {
            return None;
        }
        let start: usize = node.text_range().start().into();
        let prefix = source.get(..start)?;
        let preceding = prefix.lines().rev().take_while(|line| {
            let trimmed = line.trim();
            trimmed.is_empty()
                || trimmed.starts_with("//")
                || trimmed.starts_with("/*")
                || trimmed.starts_with("*")
                || trimmed.ends_with("*/")
                || trimmed.starts_with("#[")
        });
        let has_safety = preceding.into_iter().any(|line| {
            let comment = line.trim_start();
            comment.to_ascii_uppercase().contains("SAFETY:")
        });
        if !has_safety {
            return None;
        }
        Some(Self {
            range: node.text_range(),
            message,
        })
    }
}

#[must_use]
pub fn check(site: SafetyCommentSite) -> Option<Candidate> {
    Some(Candidate {
        lint: &LINT,
        range: site.range,
        message: site.message,
    })
}

#[cfg(test)]
#[path = "tests/unnecessary_safety_comment.rs"]
mod tests;
