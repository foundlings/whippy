use crate::option_transform::{Container, Proof, Site, closure, empty_blocks};
use ra_ap_syntax::{AstNode, ast, ast::HasName};

pub static LINT: whippy_levels::Lint<'static> = whippy_levels::Lint {
    name: "clippy::manual_option_zip",
    groups: &["clippy::all", "clippy::complexity", "clippy::default"],
    default: whippy_levels::Level::Warn,
};

#[must_use]
pub fn lower(call: &ast::MethodCallExpr) -> Option<Site> {
    if call.name_ref()?.text() != "and_then" {
        return None;
    }
    let (outer_pat, outer_body) = closure(crate::option_transform::one(call)?)?;
    let ast::Pat::IdentPat(outer_binding) = outer_pat else {
        return None;
    };
    let ast::Expr::MethodCallExpr(map) = empty_blocks(outer_body)? else {
        return None;
    };
    if map.name_ref()?.text() != "map" {
        return None;
    }
    if !matches!(
        crate::extraction::ungroup(map.receiver()?)?,
        ast::Expr::PathExpr(_)
    ) {
        return None;
    }
    let (inner_pat, inner_body) = closure(crate::option_transform::one(&map)?)?;
    let ast::Pat::IdentPat(inner_binding) = inner_pat else {
        return None;
    };
    let ast::Expr::TupleExpr(tuple) = empty_blocks(inner_body)? else {
        return None;
    };
    let elements = tuple.fields().collect::<Vec<_>>();
    if elements.len() != 2 {
        return None;
    }
    let outer_name = outer_binding.name()?.text().to_string();
    let inner_name = inner_binding.name()?.text().to_string();
    let first = elements.first()?.syntax().text().to_string();
    let second = elements.get(1)?.syntax().text().to_string();
    if !((first == outer_name && second == inner_name)
        || (first == inner_name && second == outer_name))
    {
        return None;
    }
    Some(Site::new(
        call.syntax(),
        &LINT,
        "manual implementation of `Option::zip`",
        [
            Proof::named_method(call, Container::Option, "and_then"),
            Proof::named_method(&map, Container::Option, "map"),
        ],
    ))
}

#[cfg(test)]
#[path = "tests/manual_option_zip.rs"]
mod tests;
