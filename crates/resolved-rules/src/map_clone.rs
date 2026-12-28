use crate::iterator_map_site::{Method, Site, bare, closure, tail};
use ra_ap_syntax::{AstNode, ast};
use whippy_evidence::IteratorMap;

pub static LINT: whippy_levels::Lint<'static> = whippy_levels::Lint {
    name: "clippy::map_clone",
    groups: &["clippy::all", "clippy::default", "clippy::style"],
    default: whippy_levels::Level::Warn,
};

#[must_use]
pub fn lower(call: &ast::MethodCallExpr) -> Option<Site> {
    let method = Method::named(call, "map")?;
    #[expect(
        clippy::wildcard_enum_match_arm,
        reason = "only a direct callback can copy or clone the item"
    )]
    match bare(method.argument()?)? {
        ast::Expr::PathExpr(_) => {},
        written @ ast::Expr::ClosureExpr(_) =>
        {
            #[expect(
                clippy::wildcard_enum_match_arm,
                reason = "other expression shapes cannot perform a direct copy or clone"
            )]
            match tail(closure(written)?.body()?)? {
                ast::Expr::MethodCallExpr(clone) => {
                    Method::named(&clone, "clone")?;
                },
                ast::Expr::PrefixExpr(deref) if deref.op_kind() == Some(ast::UnaryOp::Deref) => {},
                ast::Expr::PathExpr(_) | ast::Expr::CallExpr(_) => {},
                _ => return None,
            }
        },
        _ => return None,
    }
    Some(Site::new(
        call.syntax().text_range(),
        call.syntax().text_range(),
        IteratorMap::MapClone,
        &LINT,
        "explicit cloning or copying in map",
    ))
}

#[cfg(test)]
#[path = "tests/map_clone.rs"]
mod tests;
