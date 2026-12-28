//! Arrays composed solely of written byte characters can be byte strings.
use crate::{item_span, literal_spelling};
use ra_ap_syntax::{AstNode, AstToken, NodeOrToken, SyntaxNode, ast, ast::HasAttrs};
use whippy_candidate::Candidate;
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::byte_char_slices",
    groups: &["clippy::all", "clippy::default", "clippy::style"],
    default: Level::Warn,
};

#[must_use]
pub fn check(node: &SyntaxNode) -> Option<Candidate> {
    let array = ast::ArrayExpr::cast(node.clone())?;
    let ast::ArrayExprKind::ElementList(elements) = array.kind() else {
        return None;
    };
    let mut elements = elements.peekable();
    elements.peek()?;
    if !elements.all(written_byte)
        || node.descendants_with_tokens().any(|child| match child {
            NodeOrToken::Node(inner) => ast::Attr::can_cast(inner.kind()),
            NodeOrToken::Token(token) => ast::Comment::can_cast(token.kind()),
        })
    {
        return None;
    }
    let grouped = literal_spelling::grouped(node);
    let borrow = grouped
        .parent()
        .and_then(ast::RefExpr::cast)
        .filter(|borrow| {
            borrow.mut_token().is_none()
                && borrow.raw_token().is_none()
                && borrow.attrs().next().is_none()
        });
    let anchor = borrow.as_ref().map_or(&grouped, AstNode::syntax);
    Some(Candidate {
        lint: &LINT,
        range: item_span(anchor)?,
        message: "can be more succinctly written as a byte str",
    })
}

fn written_byte(mut expression: ast::Expr) -> bool {
    while let ast::Expr::ParenExpr(paren) = expression {
        let Some(inner) = paren.expr() else {
            return false;
        };
        expression = inner;
    }
    literal_spelling::token(expression.syntax())
        .and_then(ast::Byte::cast)
        .is_some()
}

#[cfg(test)]
#[path = "tests/byte_char_slices.rs"]
mod tests;
