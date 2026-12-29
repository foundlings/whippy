use ra_ap_syntax::ast::HasArgList;
use ra_ap_syntax::{AstNode, ast};
use whippy_evidence::FutureCheck;
use whippy_levels::{Level, Lint};

use crate::future_site::Site;

pub static LINT: Lint<'static> = Lint {
    name: "clippy::waker_clone_wake",
    groups: &["clippy::all", "clippy::default", "clippy::perf"],
    default: Level::Warn,
};

#[must_use]
pub fn lower(call: &ast::MethodCallExpr) -> Option<Site> {
    if call.name_ref()?.text() != "wake" || call.arg_list()?.args().next().is_some() {
        return None;
    }
    let ast::Expr::MethodCallExpr(clone) = call.receiver()? else {
        return None;
    };
    if clone.name_ref()?.text() != "clone" || clone.arg_list()?.args().next().is_some() {
        return None;
    }

    Some(Site {
        queried: clone.syntax().text_range(),
        range: call.syntax().text_range(),
        lint: &LINT,
        proof: FutureCheck::WakerClone,
        message: "cloning a `Waker` only to wake it",
    })
}

#[cfg(test)]
#[path = "tests/waker_clone_wake.rs"]
mod tests;
