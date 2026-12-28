use ra_ap_syntax::{
    AstNode, SyntaxNode,
    ast::{self, Pat, RangeItem, RangeOp},
};
use whippy_candidate::Candidate;
use whippy_levels::{Level, Lint};
use crate::range_literals::unparen;

pub static LINT: Lint<'static> = Lint {
    name: "clippy::almost_complete_range",
    groups: &["clippy::all", "clippy::suspicious"],
    default: Level::Warn,
};

fn expression(expression: ast::Expr) -> Option<ast::Literal> {
    let ast::Expr::Literal(literal) = unparen(expression)? else {
        return None;
    };
    Some(literal)
}

fn pattern(pattern: Pat) -> Option<ast::Literal> {
    let Pat::LiteralPat(pat) = pattern else {
        return None;
    };
    pat.literal()
}

#[must_use]
pub fn check(node: &SyntaxNode) -> Option<Candidate> {
    let (start, end) = if ast::RangeExpr::can_cast(node.kind()) {
        let range = ast::RangeExpr::cast(node.clone())?;
        if !matches!(range.op_kind()?, RangeOp::Exclusive) {
            return None;
        }
        (expression(range.start()?)?, expression(range.end()?)?)
    } else if ast::RangePat::can_cast(node.kind()) {
        let range = ast::RangePat::cast(node.clone())?;
        if !matches!(range.op_kind()?, RangeOp::Exclusive) {
            return None;
        }
        (pattern(range.start()?)?, pattern(range.end()?)?)
    } else {
        return None;
    };
    let start = start.token();
    let end = end.token();
    if !matches!(
        (start.text(), end.text()),
        ("'a'", "'z'")
            | ("'A'", "'Z'")
            | ("'0'", "'9'")
            | ("b'a'", "b'z'")
            | ("b'A'", "b'Z'")
            | ("b'0'", "b'9'")
    ) {
        return None;
    }
    Some(Candidate {
        lint: &LINT,
        range: node.text_range(),
        message: "almost complete ascii range",
    })
}

#[cfg(test)]
#[path = "tests/almost_complete_range.rs"]
mod tests;
