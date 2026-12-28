use ra_ap_syntax::{AstNode, ast};
use whippy_candidate::Candidate;
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::needless_range_loop",
    groups: &["clippy::all", "clippy::default", "clippy::style"],
    default: Level::Warn,
};

pub fn check(node: &ra_ap_syntax::SyntaxNode) -> Option<Candidate> {
    let loop_expr = ast::ForExpr::cast(node.clone())?;
    let pattern = loop_expr.pat()?.syntax().text().to_string();
    let iterable = loop_expr
        .syntax()
        .children()
        .filter_map(ast::Expr::cast)
        .next()?
        .syntax()
        .text()
        .to_string();
    let Some(collection) = iterable
        .strip_prefix("0..")
        .and_then(|range| range.strip_suffix(".len()"))
    else {
        return None;
    };
    if crate::manual_memcpy::check(node).is_some() {
        return None;
    }
    let body = loop_expr
        .syntax()
        .children()
        .filter_map(ast::BlockExpr::cast)
        .next()?
        .syntax()
        .text()
        .to_string();
    (body.contains(&format!("{collection}[{pattern}]"))).then_some(Candidate {
        lint: &LINT,
        range: loop_expr.syntax().text_range(),
        message: "the loop variable is used to index a collection",
    })
}

#[cfg(test)]
#[path = "tests/needless_range_loop.rs"]
mod tests;
