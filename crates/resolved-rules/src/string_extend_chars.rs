use crate::string_sites::{method, one_argument, peel, range, fact, Site};
use ra_ap_syntax::{ast};
use whippy_evidence::StringFact;

pub static LINT: whippy_levels::Lint<'static> = whippy_levels::Lint {
    name: "clippy::string_extend_chars",
    groups: &["clippy::style", "clippy::all", "clippy::default"],
    default: whippy_levels::Level::Warn,
};

pub(crate) fn lower(call: &ast::MethodCallExpr) -> Option<Site> {
    let chars = method(one_argument(call)?, &["chars"], 0)?;
    let receiver = peel(chars.receiver()?)?;
    if matches!(receiver, ast::Expr::MacroExpr(_)) {
        return None;
    }
    Some(Site::new(
        &LINT,
        range(call),
        "calling extend with a string's chars iterator",
        [
            fact(call, StringFact::Extend),
            fact(&chars, StringFact::StrMethod),
            fact(&receiver, StringFact::StringLike),
        ],
    ))
}

#[cfg(test)]
#[path = "tests/string_extend_chars.rs"]
mod tests;
