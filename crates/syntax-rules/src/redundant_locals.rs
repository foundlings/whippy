//! A primitive local is rebound under the same name and mutability.
use whippy_candidate::Candidate;
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::redundant_locals",
    groups: &["clippy::suspicious", "clippy::all", "clippy::default"],
    default: Level::Warn,
};

use crate::{
    assignment_binding::{BindingSource, primitive, resolve, simple_binding},
    assignment_syntax::local_name,
    tail_position::unparenthesized,
};
use ra_ap_syntax::{AstNode, ast, ast::HasName};

#[must_use]
pub fn check(local: &ast::LetStmt) -> Option<Candidate> {
    if local.ty().is_some() || local.let_else().is_some() {
        return None;
    }
    let pattern = simple_binding(local.pat()?)?;
    let value = unparenthesized(local.initializer()?)?;
    if pattern.name()?.text() != local_name(&value)? {
        return None;
    }
    let from = resolve(&value)?;
    let mutable = pattern.mut_token().is_some();
    if mutable != from.pattern.mut_token().is_some() {
        return None;
    }
    if mutable
        && match &from.source {
            BindingSource::Local(previous) => previous.syntax().parent() != local.syntax().parent(),
            BindingSource::Parameter(_) => true,
        }
    {
        return None;
    }
    primitive(&value)?;
    Some(Candidate {
        lint: &LINT,
        range: local.syntax().text_range(),
        message: "redundant redefinition of a local binding",
    })
}

#[cfg(test)]
#[path = "tests/redundant_locals.rs"]
mod tests;
