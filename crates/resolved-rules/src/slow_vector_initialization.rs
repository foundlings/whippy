pub static LINT: whippy_levels::Lint<'static> = whippy_levels::Lint {
    name: "clippy::slow_vector_initialization",
    groups: &["clippy::perf", "clippy::all", "clippy::default"],
    default: whippy_levels::Level::Warn,
};

#[cfg(test)]
#[path = "tests/slow_vector_initialization.rs"]
mod tests;

use crate::vector::{Creation, Initialization, Required, Site, call_name, method, unparen, zero};
use ra_ap_syntax::{
    AstNode,
    ast::{self, HasArgList},
};
use whippy_evidence::Want;

#[must_use]
pub fn lower(init: &Initialization) -> Option<Site> {
    if matches!(init.creation, Creation::Default) {
        return None;
    }
    let ast::Expr::MethodCallExpr(call) = unparen(init.following().next()?)? else {
        return None;
    };
    if !init.is_binding(&call.receiver()?) {
        return None;
    }
    let list = call.arg_list()?;
    let mut args = list.args();
    let first = unparen(args.next()?)?;
    let (length, repeat) = match call.name_ref()?.text() {
        "resize" if zero(&unparen(args.next()?)?) && args.next().is_none() => (first, None),
        "extend" if args.next().is_none() => {
            let take = method(first, "take")?;
            let ast::Expr::CallExpr(repeat) = unparen(take.receiver()?)? else {
                return None;
            };
            if call_name(&repeat)?.text() != "repeat"
                || !zero(&unparen(repeat.arg_list()?.args().next()?)?)
            {
                return None;
            }
            let list = take.arg_list()?;
            let mut args = list.args();
            let len = unparen(args.next()?)?;
            if args.next().is_some() {
                return None;
            }
            (len, Some(repeat.syntax().text_range()))
        },
        _ => return None,
    };
    if let Creation::Capacity(capacity) = &init.creation {
        let equal = capacity
            .syntax()
            .descendants_with_tokens()
            .filter_map(ra_ap_syntax::NodeOrToken::into_token)
            .filter(|t| !t.kind().is_trivia())
            .map(|t| t.text().to_owned())
            .eq(length
                .syntax()
                .descendants_with_tokens()
                .filter_map(ra_ap_syntax::NodeOrToken::into_token)
                .filter(|t| !t.kind().is_trivia())
                .map(|t| t.text().to_owned()));
        let uses_capacity = method(length, "capacity").is_some_and(|capacity| {
            capacity
                .arg_list()
                .is_some_and(|args| args.args().next().is_none())
                && capacity
                    .receiver()
                    .is_some_and(|receiver| init.is_binding(&receiver))
        });
        if !equal && !uses_capacity {
            return None;
        }
    }
    let mut site = Site::new(
        &LINT,
        init.value.cover(call.syntax().text_range()),
        "slow zero-filling initialization",
    );
    init.confirm(&mut site);
    if let Some(repeat) = repeat {
        site.boolean(repeat, Want::StandardRepeat);
    } else {
        site.require(
            call.syntax().text_range(),
            Want::Definition,
            Required::InherentVec,
        );
    }
    Some(site)
}
