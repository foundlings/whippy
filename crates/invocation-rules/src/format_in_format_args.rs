use ra_ap_syntax::AstNode;
use whippy_evidence::{MacroOperand, Want};

use crate::format_calls::{Check, Format, begins_macro, question};

pub static LINT: whippy_levels::Lint<'static> = whippy_levels::Lint {
    name: "clippy::format_in_format_args",
    groups: &["clippy::all", "clippy::default", "clippy::perf"],
    default: whippy_levels::Level::Warn,
};

pub(crate) fn checks<'a>(format: &'a Format<'_>) -> impl Iterator<Item = Check> + 'a {
    format
        .plain_arguments()
        .filter(|expr| begins_macro(expr, "format"))
        .filter_map(|expr| {
            Some(Check {
                lint: &LINT,
                message: "nested `format!` in formatting arguments",
                range: format.range,
                evidence: Some(question(
                    format.source(expr.syntax().text_range())?,
                    Want::MacroOperand(MacroOperand::StandardFormat),
                )),
            })
        })
}

#[cfg(test)]
#[path = "tests/format_in_format_args.rs"]
mod tests;
