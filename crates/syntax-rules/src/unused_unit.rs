//! Explicit empty tuple types carry no information beyond unit.
use ra_ap_syntax::{AstNode, NodeOrToken, SyntaxKind, SyntaxNode, ast};
use whippy_candidate::Candidate;
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::unused_unit",
    groups: &["clippy::default", "clippy::style"],
    default: Level::Warn,
};

#[must_use]
pub fn check(node: &SyntaxNode) -> Option<Candidate> {
    let function = node.ancestors().find_map(ast::Fn::cast)?;
    // Async signatures describe the output of the generated future.
    if function.async_token().is_some() {
        return None;
    }
    let output = function.ret_type()?;
    let ty = output.ty()?;
    if ty.syntax() != node {
        return None;
    }
    let ast::Type::TupleType(tuple) = ast::Type::cast(node.clone())? else {
        return None;
    };
    if tuple.fields().next().is_some() {
        return None;
    }
    let output_range = output.syntax().text_range();
    let start = output
        .syntax()
        .descendants_with_tokens()
        .filter_map(NodeOrToken::into_token)
        .find(|token| token.text() == "->")
        .and_then(|arrow| arrow.prev_token())
        .filter(|token| token.kind() == SyntaxKind::WHITESPACE)
        .map_or(output_range.start(), |token| token.text_range().start());
    Some(Candidate {
        lint: &LINT,
        range: ra_ap_syntax::TextRange::new(start, output_range.end()),
        message: "unneeded unit return type",
    })
}

#[cfg(test)]
#[path = "tests/unused_unit.rs"]
mod tests;
