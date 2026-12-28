use ra_ap_syntax::{AstNode, ast};
use whippy_candidate::Candidate;
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::manual_pop_if",
    groups: &["clippy::all", "clippy::default", "clippy::complexity"],
    default: Level::Warn,
};

pub fn check(node: &ra_ap_syntax::SyntaxNode) -> Option<Candidate> {
    let expression = ast::IfExpr::cast(node.clone())?;
    let condition = expression.condition()?.syntax().text().to_string();
    let body = expression.then_branch()?.syntax().text().to_string();
    if !condition.contains(".last().is_some_and(") || !body.contains(".pop().unwrap()") {
        return None;
    }
    let collection = condition.split(".last()").next()?.trim();
    body.contains(&format!("{collection}.pop().unwrap()"))
        .then_some(Candidate {
            lint: &LINT,
            range: expression.syntax().text_range(),
            message: "manual implementation of `pop_if` methods",
        })
}

#[cfg(test)]
#[path = "tests/manual_pop_if.rs"]
mod tests;
