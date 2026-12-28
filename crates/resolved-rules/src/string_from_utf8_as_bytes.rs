use crate::string_sites::{method, one_argument, peel, range, fact, Site};
use ra_ap_syntax::{
    ast::{self, RangeItem, RangeOp},
};
use whippy_evidence::StringFact;

pub static LINT: whippy_levels::Lint<'static> = whippy_levels::Lint {
    name: "clippy::string_from_utf8_as_bytes",
    groups: &["clippy::complexity", "clippy::all", "clippy::default"],
    default: whippy_levels::Level::Warn,
};

pub(crate) fn lower(call: &ast::CallExpr) -> Option<Site> {
    let ast::Expr::RefExpr(reference) = peel(one_argument(call)?)? else {
        return None;
    };
    if reference.raw_token().is_some() {
        return None;
    }
    let ast::Expr::IndexExpr(index) = peel(reference.expr()?)? else {
        return None;
    };
    let ast::Expr::RangeExpr(bounds) = peel(index.index()?)? else {
        return None;
    };
    if bounds.start().is_none()
        || bounds.end().is_none()
        || bounds.op_kind() != Some(RangeOp::Exclusive)
    {
        return None;
    }
    let bytes = method(index.base()?, &["as_bytes"], 0)?;
    Some(Site::new(
        &LINT,
        range(call),
        "converting sliced string bytes back to UTF-8",
        [
            fact(call, StringFact::FromUtf8),
            fact(&bytes, StringFact::StringOrStrMethod),
        ],
    ))
}

#[cfg(test)]
#[path = "tests/string_from_utf8_as_bytes.rs"]
mod tests;
