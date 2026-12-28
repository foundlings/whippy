use crate::string_sites::{method, one_argument, peel, range, fact, Site};
use ra_ap_syntax::{
    ast::{self, HasArgList},
};
use whippy_evidence::StringFact;

pub static LINT: whippy_levels::Lint<'static> = whippy_levels::Lint {
    name: "clippy::manual_str_repeat",
    groups: &["clippy::perf", "clippy::all", "clippy::default"],
    default: whippy_levels::Level::Warn,
};

pub(crate) fn lower(call: &ast::MethodCallExpr) -> Option<Site> {
    if call.arg_list()?.args().next().is_some() {
        return None;
    }
    let take = method(call.receiver()?, &["take"], 1)?;
    let ast::Expr::CallExpr(repeat) = peel(take.receiver()?)? else {
        return None;
    };
    let element = peel(one_argument(&repeat)?)?;
    if matches!(element, ast::Expr::MacroExpr(_))
        || matches!(peel(one_argument(&take)?)?, ast::Expr::MacroExpr(_))
    {
        return None;
    }
    let mut requirements = vec![
        fact(call, StringFact::IteratorMethod),
        fact(call, StringFact::OwnedString),
        fact(&take, StringFact::IteratorMethod),
        fact(&repeat, StringFact::RepeatFunction),
    ];
    if !matches!(&element, ast::Expr::Literal(literal) if matches!(literal.kind(), ast::LiteralKind::Char(_)))
    {
        requirements.push(fact(&element, StringFact::RepeatElement));
    }
    Some(Site::new(
        &LINT,
        range(call),
        "manual implementation of str::repeat using iterators",
        requirements,
    ))
}

#[cfg(test)]
#[path = "tests/manual_str_repeat.rs"]
mod tests;
