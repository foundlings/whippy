use crate::extraction::{Site, ungroup};
use ra_ap_syntax::{AstNode, ast};
use whippy_evidence::Want;

pub static LINT: whippy_levels::Lint<'static> = whippy_levels::Lint {
    name: "clippy::err_expect",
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
    let projection = receiver.name_ref()?;
    (projection.text() == "err").then(|| {
        Site::new(
            call,
            projection.syntax(),
            &LINT,
            Want::DebugDiscardedVariant,
            "called err().expect() on a Result whose success value implements Debug",
        )
    })
}

#[cfg(test)]
#[path = "tests/err_expect.rs"]
mod tests;
