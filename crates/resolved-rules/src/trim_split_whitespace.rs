use crate::string_sites::{method, fact, Site};
use ra_ap_syntax::{
    AstNode, TextRange,
    ast::{self, HasArgList},
};
use whippy_evidence::StringFact;

pub static LINT: whippy_levels::Lint<'static> = whippy_levels::Lint {
    name: "clippy::trim_split_whitespace",
    groups: &["clippy::style", "clippy::all", "clippy::default"],
    default: whippy_levels::Level::Warn,
};

pub(crate) fn lower(call: &ast::MethodCallExpr) -> Option<Site> {
    if call.arg_list()?.args().next().is_some() {
        return None;
    }
    let trim = method(call.receiver()?, &["trim", "trim_start", "trim_end"], 0)?;
    let range = TextRange::new(
        trim.name_ref()?.syntax().text_range().start(),
        call.name_ref()?.syntax().text_range().start(),
    );
    Some(Site::new(
        &LINT,
        range,
        "trimming before splitting on whitespace is redundant",
        [
            fact(call, StringFact::StrMethod),
            fact(&trim, StringFact::StrMethod),
        ],
    ))
}

#[cfg(test)]
#[path = "tests/trim_split_whitespace.rs"]
mod tests;
