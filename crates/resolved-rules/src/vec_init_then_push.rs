pub static LINT: whippy_levels::Lint<'static> = whippy_levels::Lint {
    name: "clippy::vec_init_then_push",
    groups: &["clippy::perf", "clippy::all", "clippy::default"],
    default: whippy_levels::Level::Warn,
};

#[cfg(test)]
#[path = "tests/vec_init_then_push.rs"]
mod tests;

use crate::vector::{Creation, Initialization, Required, Site};
use ra_ap_syntax::{
    AstNode,
    ast::{self, HasArgList},
};
use whippy_evidence::Want;

#[must_use]
pub fn lower(init: &Initialization) -> Option<Site> {
    let mut following = init.following();
    let mut count = 0_i128;
    let last = loop {
        let Some(expr) = following.next() else {
            break None;
        };
        if init
            .call_on_binding(expr.clone(), "push")
            .and_then(|call| call.arg_list())
            .is_some_and(|args| args.args().count() == 1)
        {
            count = count.saturating_add(1);
        } else {
            break Some(expr);
        }
    };
    if count == 0 {
        return None;
    }

    // A small run immediately followed by more vector mutation may waste capacity.
    let extends_later = last.into_iter().chain(following).any(|expr| {
        expr.syntax()
            .descendants()
            .filter_map(ast::MethodCallExpr::cast)
            .any(|call| {
                matches!(
                    call.name_ref().as_ref().map(ast::NameRef::text),
                    Some(
                        "append"
                            | "extend"
                            | "extend_from_slice"
                            | "extend_from_within"
                            | "insert"
                            | "push"
                            | "reserve"
                            | "reserve_exact"
                            | "resize"
                            | "resize_with"
                            | "clear"
                            | "drain"
                            | "pop"
                            | "remove"
                            | "retain"
                            | "truncate"
                    )
                ) && call
                    .receiver()
                    .is_some_and(|receiver| init.is_binding(&receiver))
            })
            || expr
                .syntax()
                .descendants()
                .filter_map(ast::RefExpr::cast)
                .any(|borrow| {
                    borrow.mut_token().is_some()
                        && borrow
                            .expr()
                            .is_some_and(|receiver| init.is_binding(&receiver))
                })
    });
    let mut site = Site::new(
        &LINT,
        init.range,
        "calls to `push` immediately after creation",
    );
    init.confirm(&mut site);
    match &init.creation {
        Creation::Capacity(capacity) => {
            let maximum = if extends_later {
                count.checked_sub(1)?
            } else {
                count
            };
            // Keep the comparison in the rule with the worker's constant result.
            site.require(
                capacity.syntax().text_range(),
                Want::DirectConstant,
                Required::AtMost(maximum),
            );
        },
        Creation::EmptyCall | Creation::Default | Creation::EmptyMacro => {
            if extends_later && count <= 3 {
                return None;
            }
        },
    }
    Some(site)
}
