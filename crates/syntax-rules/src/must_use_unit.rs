use ra_ap_syntax::{
    AstNode,
    ast::{self, HasAttrs},
};
use whippy_candidate::Candidate;
use whippy_levels::{Level, Lint};
use crate::method_signature::{header, output};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::must_use_unit",
    groups: &["clippy::style", "clippy::all"],
    default: Level::Warn,
};

#[must_use]
pub fn check(function: &ast::Fn) -> Option<Candidate> {
    if !function
        .attrs()
        .any(|attr| attr.simple_name().as_deref() == Some("must_use"))
        || function
            .syntax()
            .parent()
            .is_some_and(|parent| ast::ExternItemList::can_cast(parent.kind()))
    {
        return None;
    }
    let unit = match output(function) {
        None => function.ret_type().is_none(),
        Some(ast::Type::TupleType(tuple)) => tuple.fields().next().is_none(),
        Some(ast::Type::NeverType(_)) => true,
        #[expect(
            clippy::wildcard_enum_match_arm,
            reason = "only explicitly written unit and never are checked"
        )]
        Some(_) => false,
    };
    unit.then_some(Candidate {
        lint: &LINT,
        range: header(function)?,
        message: "this unit-returning function has a `#[must_use]` attribute",
    })
}

#[cfg(test)]
#[path = "tests/must_use_unit.rs"]
mod tests;
