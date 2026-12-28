use ra_ap_syntax::{AstNode, TextRange, ast};
use whippy_evidence::{MacroOperand, Want};
use crate::format_calls::{Check, question};

pub static LINT: whippy_levels::Lint<'static> = whippy_levels::Lint {
    name: "clippy::assertions_on_constants",
    groups: &["clippy::all", "clippy::default", "clippy::style"],
    default: whippy_levels::Level::Warn,
};

pub(crate) fn check(
    condition: &ast::Expr,
    range: TextRange,
    operand: TextRange,
    name: &str,
) -> Option<Check> {
    let literal = crate::bool_assert_comparison::literal(condition);
    if literal.is_none()
        && condition
            .syntax()
            .descendants()
            .filter_map(ast::Expr::cast)
            .any(|expr| {
                !matches!(
                    expr,
                    ast::Expr::Literal(_)
                        | ast::Expr::PathExpr(_)
                        | ast::Expr::ParenExpr(_)
                        | ast::Expr::PrefixExpr(_)
                        | ast::Expr::BinExpr(_)
                )
            })
    {
        return None;
    }
    let message = match literal {
        Some(false) if name == "debug_assert" => return None,
        Some(true) => "this assertion is always `true`",
        Some(false) => "this assertion is always `false`",
        None => "this assertion has a constant value",
    };
    Some(Check {
        lint: &LINT,
        message,
        range,
        evidence: literal
            .is_none()
            .then(|| question(operand, Want::MacroOperand(MacroOperand::ConstantAssertion))),
    })
}

#[cfg(test)]
#[path = "tests/assertions_on_constants.rs"]
mod tests;
