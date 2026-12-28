//! Report a simple while predicate when its local names have no written mutation in the body.
use ra_ap_syntax::{AstNode, SyntaxNode, ast, ast::HasLoopBody};
use whippy_candidate::Candidate;
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::while_immutable_condition",
    groups: &["clippy::correctness", "clippy::default", "clippy::all"],
    default: Level::Deny,
};

#[must_use]
pub fn check(node: &SyntaxNode) -> Option<Candidate> {
    let loop_expr = ast::WhileExpr::cast(node.clone())?;
    let condition = loop_expr.condition()?;
    let body = loop_expr.loop_body()?;
    let condition_text = condition.syntax().text().to_string();
    if condition_text.contains('(') || condition_text.contains('!') {
        return None;
    }
    let names: Vec<String> = condition
        .syntax()
        .descendants()
        .filter_map(ast::NameRef::cast)
        .map(|name| name.text().to_string())
        .collect();
    let function = node.ancestors().find_map(ast::Fn::cast)?;
    let function_text = function.syntax().text().to_string();
    let loop_text = node.text().to_string();
    let before_loop = function_text.split_once(&loop_text)?.0;
    if names.is_empty()
        || names.iter().any(|name| {
            !before_loop.contains(&format!("let {name}"))
                && !before_loop.contains(&format!("let mut {name}"))
                && !before_loop.contains(&format!("{name}:"))
        })
    {
        return None;
    }
    let body_text = body.syntax().text().to_string();
    if names.iter().any(|name| {
        body_text.contains(&format!("{name} ="))
            || body_text.contains(&format!("{name} +="))
            || body_text.contains(&format!("{name} -="))
            || body_text.contains(&format!("&mut {name}"))
    }) {
        return None;
    }
    Some(Candidate {
        lint: &LINT,
        range: condition.syntax().text_range(),
        message: "variables in the condition are not mutated in the loop body",
    })
}

#[cfg(test)]
#[path = "tests/while_immutable_condition.rs"]
mod tests;
