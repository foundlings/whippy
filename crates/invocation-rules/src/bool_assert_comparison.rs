use ra_ap_syntax::{
    AstNode, TextRange,
    ast::{self, LiteralKind},
};
use whippy_evidence::{MacroOperand, Want};
use crate::format_calls::{Check, question, unparenthesized};

pub static LINT: whippy_levels::Lint<'static> = whippy_levels::Lint {
    name: "clippy::bool_assert_comparison",
    groups: &["clippy::all", "clippy::default", "clippy::style"],
    default: whippy_levels::Level::Warn,
};

pub(crate) fn literal(expression: &ast::Expr) -> Option<bool> {
    let ast::Expr::Literal(literal) = unparenthesized(expression.clone()) else {
        return None;
    };
    let LiteralKind::Bool(value) = literal.kind() else {
        return None;
    };
    Some(value)
}

pub(crate) fn check(
    left: &ast::Expr,
    right: &ast::Expr,
    range: TextRange,
    source: impl Fn(TextRange) -> Option<TextRange>,
) -> Option<Check> {
    let operand = match (literal(left), literal(right)) {
        (None, Some(_)) => left,
        (Some(_), None) => right,
        _ => return None,
    };
    let operand = unparenthesized(operand.clone());
    Some(Check {
        lint: &LINT,
        message: "assertion compares with a literal bool",
        range,
        evidence: Some(question(
            source(operand.syntax().text_range())?,
            Want::MacroOperand(MacroOperand::BooleanComparison),
        )),
    })
}

#[cfg(test)]
#[path = "tests/bool_assert_comparison.rs"]
mod tests;
