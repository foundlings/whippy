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
    if expression.else_branch().is_some() {
        return None;
    }
    let condition = expression.condition()?.syntax().text().to_string();
    let body = expression.then_branch()?.syntax().text().to_string();
    if !condition.contains(".last().is_some_and(") || !body.contains(".pop().unwrap()") {
        return None;
    }
    let collection = condition.split(".last()").next()?.trim();
    if has_explicit_nonstandard_type(&expression, collection) || msrv_is_below(&expression, (1, 86))
    {
        return None;
    }
    body.contains(&format!("{collection}.pop().unwrap()"))
        .then_some(Candidate {
            lint: &LINT,
            range: expression.syntax().text_range(),
            message: "manual implementation of `pop_if` methods",
        })
}

fn has_explicit_nonstandard_type(expression: &ast::IfExpr, collection: &str) -> bool {
    let Some(function) = expression.syntax().ancestors().find_map(ast::Fn::cast) else {
        return false;
    };
    let text = function.syntax().text().to_string();
    let declaration = format!("{collection}:");
    text.lines()
        .filter_map(|line| line.split_once(&declaration).map(|(_, tail)| tail.trim()))
        .any(|tail| {
            let ty = tail
                .split(['=', ',', ')', ';'])
                .next()
                .unwrap_or_default()
                .trim();
            ![
                "Vec<",
                "VecDeque<",
                "BinaryHeap<",
                "std::vec::Vec<",
                "std::collections::VecDeque<",
                "std::collections::BinaryHeap<",
            ]
            .iter()
            .any(|known| ty.starts_with(known))
        })
}

fn msrv_is_below(expression: &ast::IfExpr, minimum: (u32, u32)) -> bool {
    let Some(function) = expression.syntax().ancestors().find_map(ast::Fn::cast) else {
        return false;
    };
    let text = function.syntax().text().to_string();
    let Some(attribute) = text.find("clippy::msrv") else {
        return false;
    };
    let Some(value) = text[attribute..].split('"').nth(1) else {
        return true;
    };
    let mut parts = value.split('.').filter_map(|part| part.parse::<u32>().ok());
    match (parts.next(), parts.next()) {
        (Some(major), Some(minor)) => (major, minor) < minimum,
        _ => true,
    }
}

#[cfg(test)]
#[path = "tests/manual_pop_if.rs"]
mod tests;
