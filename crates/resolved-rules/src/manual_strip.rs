use ra_ap_syntax::AstToken as _;
use ra_ap_syntax::ast::HasName as _;
use ra_ap_syntax::ast::RangeItem as _;
use crate::string_sites::{fact, range, Site};
use ra_ap_syntax::{
    AstNode,
    ast::{self, HasArgList},
};
use whippy_evidence::StringFact;

pub static LINT: whippy_levels::Lint<'static> = whippy_levels::Lint {
    name: "clippy::manual_strip",
    groups: &["clippy::complexity", "clippy::default"],
    default: whippy_levels::Level::Warn,
};

pub(crate) fn lower(call: &ast::MethodCallExpr) -> Option<Site> {
    let spelling = call.name_ref()?;
    let method = spelling.text();
    let prefix = match method {
        "starts_with" => true,
        "ends_with" => false,
        _ => return None,
    };
    let receiver = call.receiver()?;
    let pattern = call.arg_list()?.args().next()?;
    let ast::Expr::Literal(literal) = pattern.clone() else {
        return None;
    };
    let ast::LiteralKind::String(token) = literal.kind() else {
        return None;
    };
    let text = token.text();
    let body = text.strip_prefix('"')?.strip_suffix('"')?;
    if !body.is_ascii() {
        return None;
    }
    let branch = call.syntax().ancestors().find_map(ast::IfExpr::cast)?;
    let branch_text = branch.then_branch()?.syntax().text().to_string();
    let target = receiver.syntax().text().to_string();
    if branch_text.contains(&format!("{target} ="))
        || branch_text.contains(&format!("{target}."))
        || branch_text.contains(&format!("&mut {target}"))
    {
        return None;
    }
    if !matches!(&receiver, ast::Expr::PathExpr(_)) {
        return None;
    }
    if !branch_text.contains(&target) {
        return None;
    }
    if branch
        .then_branch()?
        .syntax()
        .descendants()
        .filter_map(ast::IdentPat::cast)
        .any(|binding| {
            binding
                .name()
                .is_some_and(|name| name.text().to_string() == target)
        })
    {
        return None;
    }
    let index = branch
        .then_branch()?
        .syntax()
        .descendants()
        .filter_map(ast::IndexExpr::cast)
        .find(|index| {
            index
                .base()
                .is_some_and(|base| base.syntax().text().to_string() == target)
        })?;
    let ast::Expr::RangeExpr(bounds) = index.index()? else {
        return None;
    };
    if prefix {
        let start = bounds.start()?;
        if start.syntax().text().to_string() != body.len().to_string() || bounds.end().is_some() {
            return None;
        }
    } else {
        return None;
    }
    let site_range = index
        .syntax()
        .parent()
        .and_then(ast::RefExpr::cast)
        .map_or_else(|| range(&index), |reference| range(&reference));
    Some(Site::new(
        &LINT,
        site_range,
        "stripping a prefix manually",
        [
            fact(call, StringFact::StringOrStrMethod),
            fact(&receiver, StringFact::StringLike),
        ],
    ))
}

#[cfg(test)]
#[path = "tests/manual_strip.rs"]
mod tests;
