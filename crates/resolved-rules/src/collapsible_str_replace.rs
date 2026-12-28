use crate::string_sites::{fact, range, Site};
use ra_ap_syntax::{
    AstNode, SyntaxNode,
    ast::{self, HasArgList},
};
use whippy_evidence::StringFact;

pub static LINT: whippy_levels::Lint<'static> = whippy_levels::Lint {
    name: "clippy::collapsible_str_replace",
    groups: &["clippy::perf", "clippy::all", "clippy::default"],
    default: whippy_levels::Level::Warn,
};

pub(crate) fn lower(node: &SyntaxNode) -> Option<Site> {
    let outer = ast::MethodCallExpr::cast(node.clone())?;
    if outer.name_ref()?.text() != "replace" {
        return None;
    }
    let inner = ast::MethodCallExpr::cast(outer.receiver()?.syntax().clone())?;
    if inner.name_ref()?.text() != "replace" {
        return None;
    }
    let args = |call: &ast::MethodCallExpr| -> Option<(ast::Expr, ast::Expr)> {
        let mut values = call.arg_list()?.args();
        let from = values.next()?;
        let to = values.next()?;
        values.next().is_none().then_some((from, to))
    };
    let (outer_from, outer_to) = args(&outer)?;
    let (inner_from, inner_to) = args(&inner)?;
    let outer_from_literal = ast::Literal::cast(outer_from.syntax().clone())?;
    let inner_from_literal = ast::Literal::cast(inner_from.syntax().clone())?;
    if outer_from.syntax().text() == inner_from.syntax().text()
        || outer_to.syntax().text() != inner_to.syntax().text()
        || !matches!(outer_from_literal.kind(), ast::LiteralKind::Char(_))
        || !matches!(inner_from_literal.kind(), ast::LiteralKind::Char(_))
    {
        return None;
    }
    Some(Site::new(
        &LINT,
        range(&outer),
        "consecutive string replacements use the same replacement",
        [
            fact(&outer, StringFact::StrMethod),
            fact(&inner, StringFact::StrMethod),
        ],
    ))
}

#[cfg(test)]
#[path = "tests/collapsible_str_replace.rs"]
mod tests;
