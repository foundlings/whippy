//! Detect the direct self-comparison shape in a written PartialEq implementation.
use ra_ap_syntax::ast::HasName as _;
use ra_ap_syntax::{AstNode, SyntaxNode, ast};
use whippy_candidate::Candidate;
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::unconditional_recursion",
    groups: &["clippy::suspicious", "clippy::default"],
    default: Level::Warn,
};

pub fn check(node: &SyntaxNode) -> Option<Candidate> {
    let function = ast::Fn::cast(node.clone())?;
    let name = function.name()?;
    if name.text() != "eq" && name.text() != "ne" {
        return None;
    }
    let implementation = node.ancestors().find_map(ast::Impl::cast)?;
    let text = implementation.syntax().text().to_string();
    if !text.contains("PartialEq") || text.contains("#[derive") {
        return None;
    }
    let body = function.body()?;
    if body.syntax().descendants().any(|child| {
        ast::IfExpr::can_cast(child.kind())
            || ast::MatchExpr::can_cast(child.kind())
            || ast::ReturnExpr::can_cast(child.kind())
    }) {
        return None;
    }
    let expected = if name.text() == "eq" { "==" } else { "!=" };
    body.syntax()
        .descendants()
        .filter_map(ast::BinExpr::cast)
        .find_map(|binary| {
            let lhs = binary.lhs()?;
            let rhs = binary.rhs()?;
            (binary.op_token()?.text() == expected
                && lhs.syntax().text().to_string() == "self"
                && rhs.syntax().text().to_string() == "other")
                .then_some(Candidate {
                    lint: &LINT,
                    range: function.fn_token()?.text_range(),
                    message: "function cannot return without recursing",
                })
        })
}

#[cfg(test)]
#[path = "tests/unconditional_recursion.rs"]
mod tests;
