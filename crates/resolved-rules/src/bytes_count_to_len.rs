use crate::string_sites::{fact, item, method, range, Site};
use ra_ap_syntax::ast::{self, HasArgList};
use whippy_evidence::{StandardItem, StringFact};

pub static LINT: whippy_levels::Lint<'static> = whippy_levels::Lint {
    name: "clippy::bytes_count_to_len",
    groups: &["clippy::complexity", "clippy::default"],
    default: whippy_levels::Level::Warn,
};

pub(crate) fn lower(call: &ast::MethodCallExpr) -> Option<Site> {
    if call.arg_list()?.args().next().is_some() {
        return None;
    }
    let bytes = method(call.receiver()?, &["bytes"], 0)?;
    let receiver = bytes.receiver()?;
    Some(Site::new(
        &LINT,
        range(call),
        "using long and hard to read `.bytes().count()`",
        [
            fact(&bytes, StringFact::StringOrStrMethod),
            item(call, StandardItem::IteratorMethod),
            fact(&receiver, StringFact::StringLike),
        ],
    ))
}

#[cfg(test)]
#[path = "tests/bytes_count_to_len.rs"]
mod tests;
