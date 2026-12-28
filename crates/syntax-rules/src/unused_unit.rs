//! Explicit empty tuple types carry no information beyond unit.
use ra_ap_syntax::{AstNode, SyntaxNode, ast};
use whippy_candidate::Candidate;
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint { name: "clippy::unused_unit", groups: &["clippy::default", "clippy::style"], default: Level::Warn };

#[must_use]
pub fn check(node: &SyntaxNode) -> Option<Candidate> {
    let function = node.ancestors().find_map(ast::Fn::cast)?;
    let output = function.ret_type()?;
    let ty = output.ty()?;
    if ty.syntax() != node { return None; }
    let ast::Type::TupleType(tuple) = ast::Type::cast(node.clone())? else { return None; };
    if tuple.fields().next().is_some() { return None; }
    Some(Candidate { lint: &LINT, range: output.syntax().text_range(), message: "unneeded unit return type" })
}

#[cfg(test)]
#[path = "tests/unused_unit.rs"]
mod tests;
