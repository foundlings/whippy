use ra_ap_syntax::{AstNode, ast};
use whippy_evidence::FutureCheck;
use whippy_levels::{Level, Lint};

use crate::future_site::Site;

pub static LINT: Lint<'static> = Lint {
    name: "clippy::manual_noop_waker",
    groups: &["clippy::all", "clippy::default", "clippy::complexity"],
    default: Level::Warn,
};

#[must_use]
pub fn lower(implementation: &ast::Impl) -> Option<Site> {
    let trait_ = implementation.trait_()?;
    if !crate::written_msrv::supports_at(implementation.syntax(), (1, 85)) {
        return None;
    }
    let mut methods = implementation.assoc_item_list()?.assoc_items().peekable();
    methods.peek()?;
    for item in methods {
        let ast::AssocItem::Fn(function) = item else {
            return None;
        };
        let body = function.body()?;
        if body.statements().next().is_some() || body.tail_expr().is_some() {
            return None;
        }
    }

    Some(Site {
        queried: implementation.syntax().text_range(),
        range: trait_.syntax().text_range(),
        lint: &LINT,
        proof: FutureCheck::WakeImplementation,
        message: "manual implementation of a no-op waker",
    })
}

#[cfg(test)]
#[path = "tests/manual_noop_waker.rs"]
mod tests;
