use crate::extraction::{Site, ungroup};
use ra_ap_syntax::{AstNode, ast};
use whippy_evidence::Want;

pub static LINT: whippy_levels::Lint<'static> = whippy_levels::Lint {
    name: "clippy::ok_expect",
    groups: &["clippy::all", "clippy::default", "clippy::style"],
    default: whippy_levels::Level::Warn,
};

#[must_use]
pub fn lower(call: &ast::MethodCallExpr) -> Option<Site> {
    if call.name_ref()?.text() != "expect" {
        return None;
    }
    let ast::Expr::MethodCallExpr(receiver) = ungroup(call.receiver()?)? else {
        return None;
    };
    (receiver.name_ref()?.text() == "ok").then(|| {
        Site::new(
            call,
            call.syntax(),
            &LINT,
            Want::DebugDiscardedVariant,
            "called ok().expect() on a Result whose error implements Debug",
        )
    })
}

#[cfg(test)]
#[path = "tests/ok_expect.rs"]
mod tests;
