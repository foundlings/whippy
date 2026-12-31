use ra_ap_syntax::{AstNode, ast};
use whippy_evidence::Want;

use crate::format_calls::{Check, Format, question};

pub static LINT: whippy_levels::Lint<'static> = whippy_levels::Lint {
    name: "clippy::useless_borrows_in_formatting",
    groups: &["clippy::default", "clippy::perf"],
    default: whippy_levels::Level::Warn,
};

pub(crate) fn checks<'a>(format: &'a Format<'_>) -> impl Iterator<Item = Check> + 'a {
    format
        .formatting_borrow_arguments()
        .filter_map(|(formatting, expression)| {
            if !matches!(expression, ast::Expr::RefExpr(_)) {
                return None;
            }
            let range = format.source(expression.syntax().text_range())?;
            Some(Check {
                lint: &LINT,
                message: "redundant reference in formatting arguments",
                range,
                evidence: Some(question(range, Want::FormattingBorrow(formatting))),
            })
        })
}

#[cfg(test)]
#[path = "tests/useless_borrows_in_formatting.rs"]
mod tests;
