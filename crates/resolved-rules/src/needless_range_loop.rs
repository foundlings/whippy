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
    let Some(_range) = loop_expr
        .syntax()
        .children()
        .filter_map(ast::RangeExpr::cast)
        .next()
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
        .next()?;
    let body_text = body.syntax().text().to_string();
    if body_text.lines().any(|line| {
        let line = line.trim();
        line.starts_with("let ")
            && line
                .split('=')
                .next()
                .is_some_and(|left| left.trim().ends_with(&pattern))
    }) {
        return None;
    }
    let bases: std::collections::BTreeSet<String> = body
        .syntax()
        .descendants()
        .filter_map(ast::IndexExpr::cast)
        .filter_map(|index| {
            let mut expressions = index.syntax().children().filter_map(ast::Expr::cast);
            let base = expressions.next()?.syntax().text().to_string();
            let subscript = expressions.next()?.syntax().text().to_string();
            (subscript == pattern).then_some(base)
        })
        .collect();
    (bases.len() == 1).then_some(Candidate {
        lint: &LINT,
        range: loop_expr.pat()?.syntax().text_range(),
        message: "the loop variable is used to index a collection",
    })
}

#[cfg(test)]
#[path = "tests/needless_range_loop.rs"]
mod tests;
