use ra_ap_syntax::{AstNode, ast};
use whippy_candidate::Candidate;
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::explicit_counter_loop",
    groups: &["clippy::all", "clippy::default", "clippy::complexity"],
    default: Level::Warn,
};

pub fn check(node: &ra_ap_syntax::SyntaxNode) -> Option<Candidate> {
    let loop_expr = ast::ForExpr::cast(node.clone())?;
    let body = loop_expr
        .syntax()
        .children()
        .filter_map(ast::BlockExpr::cast)
        .next()?
        .syntax()
        .text()
        .to_string();
    let assignment = body.split("+=").next()?.split_whitespace().last()?;
    if assignment.is_empty()
        || !body.contains("+= 1")
        || identifier_occurrences(&body, assignment) != 1
        || ["if ", "while ", "continue", "break"]
            .iter()
            .any(|word| body.contains(word))
    {
        return None;
    }
    let owner = loop_expr
        .syntax()
        .ancestors()
        .find_map(ast::BlockExpr::cast)?;
    let prefix = owner.syntax().text().to_string();
    (prefix.contains(&format!("let mut {assignment} = 0"))
        && identifier_occurrences(&prefix, assignment) == 2)
        .then_some(Candidate {
            lint: &LINT,
            range: loop_expr.syntax().text_range(),
            message: "the variable used as a loop counter can be used directly",
        })
}

fn identifier_occurrences(source: &str, name: &str) -> usize {
    source
        .split(|character: char| !character.is_ascii_alphanumeric() && character != '_')
        .filter(|word| *word == name)
        .count()
}

#[cfg(test)]
#[path = "tests/explicit_counter_loop.rs"]
mod tests;
