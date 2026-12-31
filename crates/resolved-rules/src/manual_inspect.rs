use ra_ap_syntax::AstNode as _;
use crate::iterator_map_site::{Method, Site, closure};
use ra_ap_syntax::ast;
use whippy_evidence::IteratorMap;

pub static LINT: whippy_levels::Lint<'static> = whippy_levels::Lint {
    name: "clippy::manual_inspect",
    groups: &["clippy::all", "clippy::default", "clippy::complexity"],
    default: whippy_levels::Level::Warn,
};

#[must_use]
pub fn lower(call: &ast::MethodCallExpr) -> Option<Site> {
    let method = Method::one_of(call, &["map", "map_err"])?;
    let callback = closure(method.argument()?)?;
    let ast::Expr::BlockExpr(block) = callback.body()? else {
        return None;
    };
    let body = block.stmt_list()?;
    body.statements().next()?;
    let ast::Expr::PathExpr(_) = body.tail_expr()? else {
        return None;
    };
    for returned in body
        .syntax()
        .descendants()
        .filter_map(ast::ReturnExpr::cast)
    {
        let owner = returned
            .syntax()
            .ancestors()
            .find_map(ast::ClosureExpr::cast)?;
        if owner == callback
            && !matches!(
                returned.expr()?,
                ast::Expr::PathExpr(_) | ast::Expr::ParenExpr(_)
            )
        {
            return None;
        }
    }
    let name = call.name_ref()?;
    let message = if name.text() == "map_err" {
        "using `map_err` over `inspect_err`"
    } else {
        "using `map` over `inspect`"
    };
    Some(Site::new(
        method.expression(),
        name.syntax().text_range(),
        IteratorMap::ManualInspect,
        &LINT,
        message,
    ))
}

#[cfg(test)]
#[path = "tests/manual_inspect.rs"]
mod tests;
