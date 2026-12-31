use crate::iterator_map_site::{Method, Site};
use ra_ap_syntax::{AstNode, ast};
use whippy_evidence::IteratorMap;
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::iter_out_of_bounds",
    groups: &["clippy::all", "clippy::default", "clippy::suspicious"],
    default: Level::Warn,
};

#[must_use]
pub fn lower(call: &ast::MethodCallExpr) -> Option<Site> {
    let method = Method::one_of(call, &["skip", "take"])?;
    let count = crate::iterator_map_site::bare(method.argument()?)?;
    if !matches!(count, ast::Expr::Literal(_) | ast::Expr::PathExpr(_)) {
        return None;
    }
    let source = crate::iterator_map_site::bare(call.receiver()?)?;
    #[expect(
        clippy::wildcard_enum_match_arm,
        reason = "Only iterator constructors and iter calls have a known length here"
    )]
    match source {
        ast::Expr::MethodCallExpr(iter) if iter.name_ref()?.text() == "iter" => {
            if let ast::Expr::ArrayExpr(array) = crate::iterator_map_site::bare(iter.receiver()?)?
                && let ast::ArrayExprKind::ElementList(items) = array.kind()
                && let ast::Expr::Literal(literal) = count
                && let ast::LiteralKind::IntNumber(number) = literal.kind()
                && let Ok(n) = number.value()
                && n <= u128::try_from(items.count()).ok()?
            {
                return None;
            }
        },
        ast::Expr::CallExpr(_) => {},
        _ => return None,
    }
    let message = match call.name_ref()?.text() {
        "skip" => "this `.skip()` call skips more items than the iterator will produce",
        "take" => "this `.take()` call takes more items than the iterator will produce",
        _ => return None,
    };
    Some(Site::new(
        method.expression(),
        call.syntax().text_range(),
        IteratorMap::OutOfBounds,
        &LINT,
        message,
    ))
}

#[cfg(test)]
#[path = "tests/iter_out_of_bounds.rs"]
mod tests;
