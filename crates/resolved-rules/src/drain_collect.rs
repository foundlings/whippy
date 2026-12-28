pub static LINT: whippy_levels::Lint<'static> = whippy_levels::Lint {
    name: "clippy::drain_collect",
    groups: &["clippy::perf", "clippy::all", "clippy::default"],
    default: whippy_levels::Level::Warn,
};

#[cfg(test)]
#[path = "tests/drain_collect.rs"]
mod tests;

use crate::vector::{Site, method, simple_name, unparen, zero};
use ra_ap_syntax::{
    AstNode,
    ast::{self, HasArgList, RangeItem, RangeOp},
};
use whippy_evidence::Want;

#[must_use]
pub fn lower(call: &ast::MethodCallExpr) -> Option<Site> {
    if call.name_ref()?.text() != "collect" || call.arg_list()?.args().next().is_some() {
        return None;
    }
    let drain = method(call.receiver()?, "drain")?;
    let list = drain.arg_list()?;
    let mut args = list.args();
    if let Some(range) = args.next() {
        let ast::Expr::RangeExpr(range) = unparen(range)? else {
            return None;
        };
        if args.next().is_some()
            || range.op_kind() != Some(RangeOp::Exclusive)
            || range.start().is_some_and(|start| !zero(&start))
        {
            return None;
        }
        if let Some(end) = range.end() {
            let len = method(end, "len")?;
            if len.arg_list()?.args().next().is_some()
                || simple_name(&len.receiver()?)?.text() != simple_name(&drain.receiver()?)?.text()
            {
                return None;
            }
        }
    }
    let range = call.syntax().text_range();
    let mut site = Site::new(
        &LINT,
        range,
        "draining all elements of a collection into a new collection of the same type",
    );
    site.boolean(range, Want::SameDrainCollection);
    Some(site)
}
