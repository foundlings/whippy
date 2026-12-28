pub static LINT: whippy_levels::Lint<'static> = whippy_levels::Lint {
    name: "clippy::extend_with_drain",
    groups: &["clippy::perf", "clippy::all", "clippy::default"],
    default: whippy_levels::Level::Warn,
};

#[cfg(test)]
#[path = "tests/extend_with_drain.rs"]
mod tests;

use crate::vector::{Required, Site, method};
use ra_ap_syntax::{
    AstNode,
    ast::{HasArgList, MethodCallExpr},
};
use whippy_evidence::Want;

#[must_use]
pub fn lower(call: &MethodCallExpr) -> Option<Site> {
    if call.name_ref()?.text() != "extend" {
        return None;
    }
    let list = call.arg_list()?;
    let mut args = list.args();
    let drain = method(args.next()?, "drain")?;
    if args.next().is_some() {
        return None;
    }
    let list = drain.arg_list()?;
    let mut args = list.args();
    let range = args.next()?;
    if args.next().is_some() {
        return None;
    }
    let mut site = Site::new(
        &LINT,
        call.syntax().text_range(),
        "use of `extend` instead of `append` for adding the full range of a second vector",
    );
    site.require(
        call.receiver()?.syntax().text_range(),
        Want::Type,
        Required::Vector,
    );
    site.require(
        drain.receiver()?.syntax().text_range(),
        Want::Type,
        Required::Vector,
    );
    site.require(
        drain.syntax().text_range(),
        Want::Definition,
        Required::InherentVec,
    );
    site.require(range.syntax().text_range(), Want::Type, Required::FullRange);
    Some(site)
}
