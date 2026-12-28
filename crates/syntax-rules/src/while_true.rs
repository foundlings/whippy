//! The condition itself must be a literal. A constant with the same value is distinct.
use ra_ap_syntax::{AstNode, SyntaxNode, TextRange, ast};
use whippy_candidate::Candidate;
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "while_true",
    groups: &[],
    default: Level::Warn,
};

#[must_use]
pub fn check(node: &SyntaxNode) -> Option<Candidate> {
    let expression = ast::WhileExpr::cast(node.clone())?;
    let mut condition = expression.condition()?;
    let end = condition.syntax().text_range().end();
    while let ast::Expr::ParenExpr(paren) = condition {
        condition = paren.expr()?;
    }
    let ast::Expr::Literal(literal) = condition else {
        return None;
    };
    if !matches!(literal.kind(), ast::LiteralKind::Bool(true)) {
        return None;
    }
    Some(Candidate {
        lint: &LINT,
        range: TextRange::new(crate::item_span(node)?.start(), end),
        message: "denote infinite loops with `loop { ... }`",
    })
}

#[cfg(test)]
#[path = "tests/while_true.rs"]
mod tests;
