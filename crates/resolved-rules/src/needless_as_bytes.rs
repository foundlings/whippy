use crate::string_sites::{method, peel, range, fact, Site};
use ra_ap_syntax::{
    ast::{self, HasArgList},
};
use whippy_evidence::StringFact;

pub static LINT: whippy_levels::Lint<'static> = whippy_levels::Lint {
    name: "clippy::needless_as_bytes",
    groups: &["clippy::complexity", "clippy::all", "clippy::default"],
    default: whippy_levels::Level::Warn,
};

pub(crate) fn lower(call: &ast::MethodCallExpr) -> Option<Site> {
    if call.arg_list()?.args().next().is_some() {
        return None;
    }
    let bytes = method(call.receiver()?, &["as_bytes", "bytes"], 0)?;
    let receiver = peel(bytes.receiver()?)?;
    if matches!(receiver, ast::Expr::MacroExpr(_)) {
        return None;
    }
    Some(Site::new(
        &LINT,
        range(call),
        "needless byte conversion before measuring a string",
        [
            fact(&bytes, StringFact::StringOrStrMethod),
            fact(&receiver, StringFact::StringLike),
            fact(call, StringFact::ByteLength),
        ],
    ))
}

#[cfg(test)]
#[path = "tests/needless_as_bytes.rs"]
mod tests;
