use crate::string_sites::{method, fact, Site};
use ra_ap_syntax::{
    AstNode, TextRange,
    ast::{self, HasArgList},
};
use whippy_evidence::StringFact;

pub static LINT: whippy_levels::Lint<'static> = whippy_levels::Lint {
    name: "clippy::redundant_as_str",
    groups: &["clippy::complexity", "clippy::all", "clippy::default"],
    default: whippy_levels::Level::Warn,
};

pub(crate) fn lower(call: &ast::MethodCallExpr) -> Option<Site> {
    if call.arg_list()?.args().next().is_some() {
        return None;
    }
    let conversion = method(call.receiver()?, &["as_str"], 0)?;
    let range = TextRange::new(
        conversion.name_ref()?.syntax().text_range().start(),
        call.syntax().text_range().end(),
    );
    Some(Site::new(
        &LINT,
        range,
        "this method can be called directly on String",
        [
            fact(&conversion, StringFact::StringMethod),
            fact(&conversion.receiver()?, StringFact::OwnedString),
            fact(call, StringFact::StrMethod),
        ],
    ))
}

#[cfg(test)]
#[path = "tests/redundant_as_str.rs"]
mod tests;
