use crate::{code_range, extraction::ungroup, iterator_steps::Site};
use ra_ap_syntax::{
    AstNode,
    ast::{self, HasLoopBody, RangeItem},
};
use whippy_evidence::IteratorCheck;
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::for_unbounded_range",
    groups: &["clippy::all", "clippy::default", "clippy::suspicious"],
    default: Level::Warn,
};

#[must_use]
pub fn lower(expression: &ast::ForExpr) -> Option<Site> {
    let ast::Expr::RangeExpr(range) = ungroup(expression.iterable()?)? else {
        return None;
    };
    if range.start().is_none() || range.end().is_some() || expression.loop_body().is_none() {
        return None;
    }
    Some(Site::new(
        expression.syntax(),
        code_range(expression.syntax()),
        &LINT,
        IteratorCheck::UnboundedRange,
        "for loop on unbounded range",
    ))
}

#[cfg(test)]
#[path = "tests/for_unbounded_range.rs"]
mod tests;
