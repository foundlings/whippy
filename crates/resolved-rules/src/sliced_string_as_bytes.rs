use crate::string_sites::{peel, range, fact, Site};
use ra_ap_syntax::{
    ast::{self, HasArgList, RangeItem},
};
use whippy_evidence::StringFact;

pub static LINT: whippy_levels::Lint<'static> = whippy_levels::Lint {
    name: "clippy::sliced_string_as_bytes",
    groups: &["clippy::perf", "clippy::all", "clippy::default"],
    default: whippy_levels::Level::Warn,
};

pub(crate) fn lower(call: &ast::MethodCallExpr) -> Option<Site> {
    if call.arg_list()?.args().next().is_some() {
        return None;
    }
    let ast::Expr::IndexExpr(index) = peel(call.receiver()?)? else {
        return None;
    };
    let ast::Expr::RangeExpr(bounds) = peel(index.index()?)? else {
        return None;
    };
    if bounds.start().is_none() && bounds.end().is_none() {
        return None;
    }
    Some(Site::new(
        &LINT,
        range(call),
        "calling as_bytes after slicing a string",
        [
            fact(call, StringFact::StrMethod),
            fact(&index.base()?, StringFact::StringLike),
        ],
    ))
}

#[cfg(test)]
#[path = "tests/sliced_string_as_bytes.rs"]
mod tests;
