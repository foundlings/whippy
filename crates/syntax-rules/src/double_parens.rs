//! Repeated grouping and redundant grouping in single-argument calls.
use ra_ap_syntax::{AstNode, SyntaxNode, ast};
use whippy_candidate::Candidate;
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::double_parens",
    groups: &["clippy::complexity", "clippy::default", "clippy::all"],
    default: Level::Warn,
};

#[must_use]
pub fn check(node: &SyntaxNode) -> Option<Candidate> {
    let group = ast::ParenExpr::cast(node.clone())?;
    group.r_paren_token()?;
    let inner = group.expr()?;
    let nested = matches!(inner, ast::Expr::ParenExpr(_) | ast::Expr::TupleExpr(_));
    let sole_argument = node
        .parent()
        .and_then(ast::ArgList::cast)
        .is_some_and(|args| args.args().nth(1).is_none());
    if !nested && !sole_argument {
        return None;
    }
    Some(Candidate {
        lint: &LINT,
        range: super::item_span(node)?,
        message: "unnecessary parentheses",
    })
}

#[cfg(test)]
#[path = "tests/double_parens.rs"]
mod tests;
