use ra_ap_syntax::{AstNode, ast};
use whippy_candidate::Candidate;
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::manual_find",
    groups: &["clippy::all", "clippy::default", "clippy::complexity"],
    default: Level::Warn,
};

pub fn check(node: &ra_ap_syntax::SyntaxNode) -> Option<Candidate> {
    let loop_expr = ast::ForExpr::cast(node.clone())?;
    let pattern = loop_expr.pat()?.syntax().text().to_string();
    let body = loop_expr
        .syntax()
        .children()
        .filter_map(ast::BlockExpr::cast)
        .next()?
        .syntax()
        .text()
        .to_string();
    let condition = body.contains("if ") && body.contains("return Some(");
    let returns_binding =
        body.contains(&format!("Some({pattern})")) || body.contains(&format!("Some(&{pattern})"));
    (condition && returns_binding).then_some(Candidate {
        lint: &LINT,
        range: loop_expr.syntax().text_range(),
        message: "manual implementation of `Iterator::find`",
    })
}

#[cfg(test)]
#[path = "tests/manual_find.rs"]
mod tests;
