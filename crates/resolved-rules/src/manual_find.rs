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
        .next()?;
    let mut statements = body.statements();
    let statement = statements.next()?;
    if statements.next().is_some() {
        return None;
    }
    let branch = statement
        .syntax()
        .descendants()
        .find_map(ast::IfExpr::cast)?;
    if branch.else_branch().is_some() {
        return None;
    }
    let branch_body = branch.then_branch()?;
    let branch_text = branch_body.syntax().text().to_string();
    if branch_text.contains('?')
        || branch_text.contains("break")
        || branch_text.contains("continue")
    {
        return None;
    }
    let return_value = branch_text.split("Some(").nth(1)?.split(')').next()?.trim();
    let returned_name = return_value.trim_start_matches('&').trim();
    let names: Vec<_> = pattern
        .split(|character: char| !character.is_ascii_alphanumeric() && character != '_')
        .filter(|name| !name.is_empty())
        .collect();
    (names.contains(&returned_name)).then_some(Candidate {
        lint: &LINT,
        range: loop_expr.syntax().text_range(),
        message: "manual implementation of `Iterator::find`",
    })
}

#[cfg(test)]
#[path = "tests/manual_find.rs"]
mod tests;
