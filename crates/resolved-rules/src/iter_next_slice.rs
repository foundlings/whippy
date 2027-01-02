use crate::iterator_steps::{Site, inner, no_arguments};
use ra_ap_syntax::{
    AstNode, ast,
    ast::{HasArgList, RangeItem},
};
use whippy_evidence::IteratorCheck;
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::iter_next_slice",
    groups: &["clippy::all", "clippy::default", "clippy::style"],
    default: Level::Warn,
};

#[must_use]
pub fn lower(call: &ast::MethodCallExpr) -> Option<Site> {
    if !no_arguments(call, "next") {
        return None;
    }
    let call_range = call.syntax().text_range();
    let in_for_iterable = call
        .syntax()
        .ancestors()
        .filter_map(ast::ForExpr::cast)
        .any(|loop_| {
            loop_
                .iterable()
                .is_some_and(|iterable| iterable.syntax().text_range().contains_range(call_range))
        });
    if in_for_iterable {
        return None;
    }
    let iter = inner(call)?;
    if !iter
        .name_ref()
        .is_some_and(|name| matches!(name.text(), "iter" | "iter_mut"))
        || iter.arg_list()?.args().next().is_some()
    {
        return None;
    }
    let mutable = iter.name_ref()?.text() == "iter_mut";
    let receiver = iter.receiver()?;
    let first = if mutable { "first_mut" } else { "first" };
    let message = match mutable {
        true => "using `.iter_mut.next()` on an array",
        false => "using `.iter.next()` on an array",
    };
    let (message, replacement) = if let ast::Expr::IndexExpr(index) = &receiver
        && let ast::Expr::RangeExpr(range) = index.index()?
    {
        if range.end().is_some() || range.op_kind()? != ast::RangeOp::Exclusive {
            return None;
        }
        let ast::Expr::Literal(start) = range.start()? else {
            return None;
        };
        let ast::LiteralKind::IntNumber(number) = start.kind() else {
            return None;
        };
        let Ok(offset) = number.value() else {
            return None;
        };
        let base = index.base()?;
        let message = if mutable {
            "using `.iter_mut.next()` on a Slice without end index"
        } else {
            "using `.iter.next()` on a Slice without end index"
        };
        let replacement = if offset == 0 {
            format!("{}.{first}()", base.syntax())
        } else if mutable {
            // The pinned get suggestion would discard mutability.
            return Some(Site::on_call(
                call,
                &LINT,
                IteratorCheck::SliceIteratorNext,
                message,
            ));
        } else {
            format!("{}.get({offset})", base.syntax())
        };
        (message, replacement)
    } else {
        (message, format!("{}.{first}()", receiver.syntax()))
    };
    Some(
        Site::on_call(call, &LINT, IteratorCheck::SliceIteratorNext, message)
            .with_direct_edit(replacement),
    )
}

#[cfg(test)]
#[path = "tests/iter_next_slice.rs"]
mod tests;
