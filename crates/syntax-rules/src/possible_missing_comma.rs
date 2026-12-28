//! An array element continued by `-`, `*` or `&&` can look like two elements.
use ra_ap_syntax::{AstNode, SyntaxNode, TextRange, ast};
use whippy_candidate::Candidate;
use whippy_levels::{Level, Lint};

use crate::source_between;

pub static LINT: Lint<'static> = Lint {
    name: "clippy::possible_missing_comma",
    groups: &["clippy::correctness", "clippy::all"],
    default: Level::Deny,
};

fn check_element(element: ast::Expr, source: &str) -> Option<Candidate> {
    let ast::Expr::BinExpr(expression) = element else {
        return None;
    };
    let (operator, binary) = expression.op_details()?;
    if !matches!(
        binary,
        ast::BinaryOp::ArithOp(ast::ArithOp::Sub | ast::ArithOp::Mul)
            | ast::BinaryOp::LogicOp(ast::LogicOp::And)
    ) {
        return None;
    }
    let left = expression.lhs()?.syntax().text_range();
    let operator_start = operator.text_range().start();
    let operator_prefix = source
        .get(..usize::from(operator_start))?
        .rsplit_once('\n')?
        .1;
    let left_prefix = source
        .get(..usize::from(left.start()))?
        .rsplit('\n')
        .next()?;
    // The operator must be the first significant text of the continuation.
    if !operator_prefix.chars().all(char::is_whitespace)
        || !source_between(source, left.end(), operator_start)?.contains('\n')
        || operator_prefix.len() > left_prefix.len()
    {
        return None;
    }
    Some(Candidate {
        lint: &LINT,
        range: TextRange::empty(left.end()),
        message: "possibly missing a comma here",
    })
}

pub fn check(node: &SyntaxNode, source: &str, candidates: &mut Vec<Candidate>) {
    let Some(array) = ast::ArrayExpr::cast(node.clone()) else {
        return;
    };
    if let ast::ArrayExprKind::ElementList(elements) = array.kind() {
        candidates.extend(elements.filter_map(|element| check_element(element, source)));
    }
}

#[cfg(test)]
#[path = "tests/possible_missing_comma.rs"]
mod tests;
