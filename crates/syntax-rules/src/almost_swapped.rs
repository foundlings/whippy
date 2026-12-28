//! Adjacent reverse assignments which overwrite the first value.
use whippy_candidate::Candidate;
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::almost_swapped",
    groups: &["clippy::correctness", "clippy::all", "clippy::default"],
    default: Level::Deny,
};

use crate::{
    assignment_sequence::{declaration, next},
    assignment_syntax::{Assignment, local_name, mentions_local, same_place},
};
use ra_ap_syntax::{AstNode, SyntaxNode, ast};

enum Target {
    Place(ast::Expr),
    Binding(String),
}

impl Target {
    fn matches(&self, value: &ast::Expr) -> bool {
        match self {
            Self::Place(place) => same_place(place, value),
            Self::Binding(name) => local_name(value).as_ref() == Some(name),
        }
    }
}

fn parts(statement: &ast::Stmt) -> Option<(Target, ast::Expr)> {
    match statement {
        ast::Stmt::LetStmt(_) => {
            let (name, value) = declaration(statement)?;
            Some((Target::Binding(name), value))
        },
        ast::Stmt::ExprStmt(_) => {
            let assignment = Assignment::statement(statement).filter(Assignment::plain)?;
            Some((Target::Place(assignment.target), assignment.value))
        },
        ast::Stmt::Item(_) => None,
    }
}

#[must_use]
pub fn check(node: &SyntaxNode) -> Option<Candidate> {
    let first = ast::Stmt::cast(node.clone())?;
    let second = next(&first)?;
    let (first_target, first_value) = parts(&first)?;
    let (second_target, second_value) = parts(&second)?;
    if matches!(&first_target, Target::Binding(name) if mentions_local(&first_value, name))
        || first_target.matches(&first_value)
        || second_target.matches(&second_value)
        || !first_target.matches(&second_value)
        || !second_target.matches(&first_value)
    {
        return None;
    }
    Some(Candidate {
        lint: &LINT,
        range: first
            .syntax()
            .text_range()
            .cover(second_value.syntax().text_range()),
        message: "these assignments look like an attempted swap",
    })
}

#[cfg(test)]
#[path = "tests/almost_swapped.rs"]
mod tests;
