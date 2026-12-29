use crate::string_sites::{fact, method, range, Site};
use ra_ap_syntax::ast::{self, HasArgList};
use whippy_evidence::StringFact;

pub static LINT: whippy_levels::Lint<'static> = whippy_levels::Lint {
    name: "clippy::bytes_nth",
    groups: &["clippy::default", "clippy::style"],
    default: whippy_levels::Level::Warn,
};

pub(crate) fn lower(call: &ast::MethodCallExpr) -> Option<Site> {
    if call.arg_list()?.args().count() != 1 {
        return None;
    }
    let bytes = method(call.receiver()?, &["bytes"], 0)?;
    let receiver = bytes.receiver()?;
    Some(Site::new(
        &LINT,
        range(call),
        "called `.bytes().nth()` on a string",
        [
            fact(&bytes, StringFact::StringOrStrMethod),
            fact(call, StringFact::IteratorMethod),
            fact(&receiver, StringFact::StringLike),
        ],
    ))
}

#[cfg(test)]
#[path = "tests/bytes_nth.rs"]
mod tests;
