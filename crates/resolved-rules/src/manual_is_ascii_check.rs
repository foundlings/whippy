use crate::string_sites::{fact, peel, range, Site};
use ra_ap_syntax::{
    AstNode, SyntaxNode,
    ast::{self, HasArgList, RangeItem},
};
use whippy_evidence::StringFact;

pub static LINT: whippy_levels::Lint<'static> = whippy_levels::Lint {
    name: "clippy::manual_is_ascii_check",
    groups: &["clippy::style", "clippy::all", "clippy::default"],
    default: whippy_levels::Level::Warn,
};

pub(crate) fn lower(node: &SyntaxNode) -> Option<Site> {
    let contains = ast::MethodCallExpr::cast(node.clone())?;
    if contains.name_ref()?.text() != "contains" {
        return None;
    }
    let mut args = contains.arg_list()?.args();
    let argument = args.next()?;
    if args.next().is_some() {
        return None;
    }
    let ast::Expr::RangeExpr(range_expr) = peel(contains.receiver()?)? else {
        return None;
    };
    if range_expr.op_kind()? != ast::RangeOp::Inclusive {
        return None;
    }
    let start = ast::Literal::cast(range_expr.start()?.syntax().clone())?;
    let end = ast::Literal::cast(range_expr.end()?.syntax().clone())?;
    let pair = (
        start.token().text().to_string(),
        end.token().text().to_string(),
    );
    if !matches!(pair, (a, b) if (a.as_str(), b.as_str()) == ("'a'", "'z'") || (a.as_str(), b.as_str()) == ("'A'", "'Z'") || (a.as_str(), b.as_str()) == ("'0'", "'9'"))
    {
        return None;
    }
    Some(Site::new(
        &LINT,
        range(&contains),
        "manual check for common ASCII character range",
        [fact(&argument, StringFact::Character)],
    ))
}

#[cfg(test)]
#[path = "tests/manual_is_ascii_check.rs"]
mod tests;
