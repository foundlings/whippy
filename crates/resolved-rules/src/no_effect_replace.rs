use crate::string_sites::{fact, range, Site};
use ra_ap_syntax::{
    AstNode,
    ast::{self, HasArgList},
};
use whippy_evidence::StringFact;

pub static LINT: whippy_levels::Lint<'static> = whippy_levels::Lint {
    name: "clippy::no_effect_replace",
    groups: &["clippy::default", "clippy::suspicious"],
    default: whippy_levels::Level::Warn,
};

pub(crate) fn lower(call: &ast::MethodCallExpr) -> Option<Site> {
    let name = call.name_ref()?;
    let expected_arity = match name.text() {
        "replace" => 2,
        "replacen" => 3,
        _ => return None,
    };
    let mut args = call.arg_list()?.args();
    let first = args.next()?;
    let second = args.next()?;
    if args.count().checked_add(2)? != expected_arity || !same_replacement(&first, &second) {
        return None;
    }
    Some(Site::new(
        &LINT,
        range(call),
        "replacing text with itself",
        [fact(call, StringFact::StringLike)],
    ))
}

fn same_replacement(first: &ast::Expr, second: &ast::Expr) -> bool {
    let ast::Expr::Literal(first) = first else {
        return first.syntax().text() == second.syntax().text();
    };
    let ast::Expr::Literal(second) = second else {
        return false;
    };
    match (first.kind(), second.kind()) {
        (ast::LiteralKind::Char(character), ast::LiteralKind::String(string)) => character
            .value()
            .ok()
            .zip(string.value().ok())
            .is_some_and(|(character, string)| string == character.to_string()),
        (ast::LiteralKind::String(first), ast::LiteralKind::String(second)) => first
            .value()
            .ok()
            .zip(second.value().ok())
            .is_some_and(|(first, second)| first == second),
        _ => first.syntax().text() == second.syntax().text(),
    }
}

#[cfg(test)]
#[path = "tests/no_effect_replace.rs"]
mod tests;
