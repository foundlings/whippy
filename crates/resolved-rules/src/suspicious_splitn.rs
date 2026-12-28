use crate::string_sites::{fact, range, Site};
use ra_ap_syntax::{
    AstNode, SyntaxNode,
    ast::{self, HasArgList},
};
use whippy_evidence::StringFact;

pub static LINT: whippy_levels::Lint<'static> = whippy_levels::Lint {
    name: "clippy::suspicious_splitn",
    groups: &["clippy::correctness", "clippy::all", "clippy::default"],
    default: whippy_levels::Level::Deny,
};

pub(crate) fn lower(node: &SyntaxNode) -> Option<Site> {
    let call = ast::MethodCallExpr::cast(node.clone())?;
    let name = call.name_ref()?.text().to_string();
    if !matches!(
        name.as_str(),
        "splitn" | "rsplitn" | "splitn_mut" | "rsplitn_mut"
    ) {
        return None;
    }
    let mut args = call.arg_list()?.args();
    let count = args.next()?;
    args.next()?;
    if args.next().is_some() || !matches!(count.syntax().text().to_string().as_str(), "0" | "1") {
        return None;
    }
    if matches!(
        call.receiver()?.syntax().text().to_string().as_str(),
        "\"\"" | "[]"
    ) {
        return None;
    }
    Some(Site::new(
        &LINT,
        range(&call),
        "split limit makes this iterator unhelpful",
        [fact(&call, StringFact::SplitMethod)],
    ))
}

#[cfg(test)]
#[path = "tests/suspicious_splitn.rs"]
mod tests;
