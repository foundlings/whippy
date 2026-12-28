use ra_ap_syntax::{AstNode, ast, ast::HasArgList};
use whippy_evidence::StringFact;

use crate::format_calls::{Check, Format, question};

pub static LINT: whippy_levels::Lint<'static> = whippy_levels::Lint {
    name: "clippy::to_string_in_format_args",
    groups: &["clippy::default", "clippy::perf"],
    default: whippy_levels::Level::Warn,
};

pub(crate) fn checks<'a>(format: &'a Format<'_>) -> impl Iterator<Item = Check> + 'a {
    format.plain_arguments().filter_map(|expression| {
        let ast::Expr::MethodCallExpr(call) = expression else {
            return None;
        };
        if call.name_ref()?.text() != "to_string" || call.arg_list()?.args().next().is_some() {
            return None;
        }
        let receiver = call.receiver()?;
        let expression_range = format.source(call.syntax().text_range())?;
        let range = format.source(ra_ap_syntax::TextRange::new(
            receiver.syntax().text_range().end(),
            call.syntax().text_range().end(),
        ))?;
        Some(Check {
            lint: &LINT,
            message: "`to_string` applied to a type that implements `Display` in formatting arguments",
            range,
            evidence: Some(question(
                expression_range,
                whippy_evidence::Want::StringFact(StringFact::DisplayToString),
            )),
        })
    })
}

#[cfg(test)]
#[path = "tests/to_string_in_format_args.rs"]
mod tests;
