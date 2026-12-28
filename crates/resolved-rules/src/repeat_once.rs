use crate::string_sites::{one_argument, peel, Requirement, range, fact, Site};
use ra_ap_syntax::{AstNode, ast};
use whippy_evidence::StringFact;

pub static LINT: whippy_levels::Lint<'static> = whippy_levels::Lint {
    name: "clippy::repeat_once",
    groups: &["clippy::complexity", "clippy::all", "clippy::default"],
    default: whippy_levels::Level::Warn,
};

pub(crate) fn lower(call: &ast::MethodCallExpr) -> Option<Site> {
    let count = one_argument(call)?;
    // A named constant is outside the upstream local evaluator.
    if matches!(peel(call.receiver()?)?, ast::Expr::MacroExpr(_))
        || count.syntax().descendants().any(|node| {
            ast::PathExpr::can_cast(node.kind()) || ast::MacroExpr::can_cast(node.kind())
        })
    {
        return None;
    }
    Some(Site::new(
        &LINT,
        range(call),
        "calling repeat with a count of one",
        [
            fact(call, StringFact::RepeatMethod),
            Requirement::ConstantOne(count.syntax().text_range()),
        ],
    ))
}

#[cfg(test)]
#[path = "tests/repeat_once.rs"]
mod tests;
