use ra_ap_syntax::{AstNode, ast};
use whippy_candidate::Candidate;
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::manual_retain",
    groups: &["clippy::all", "clippy::default", "clippy::perf"],
    default: Level::Warn,
};

pub fn check(node: &ra_ap_syntax::SyntaxNode) -> Option<Candidate> {
    let expression = ast::Expr::cast(node.clone())?;
    let text = expression.syntax().text().to_string();
    if !text.contains(".filter(") || !text.ends_with(".collect()") {
        return None;
    }
    let assignment = expression
        .syntax()
        .ancestors()
        .find_map(ast::BinExpr::cast)?;
    if assignment.op_token()?.text() != "=" {
        return None;
    }
    let owner = expression.syntax().ancestors().find_map(ast::Stmt::cast)?;
    let statement = owner.syntax().text().to_string();
    let left = statement.split('=').next()?.trim();
    let source = text
        .split(".into_iter()")
        .next()
        .or_else(|| text.split(".iter()").next())?
        .trim();
    (left == source).then_some(Candidate {
        lint: &LINT,
        range: assignment.syntax().text_range(),
        message: "this expression can be written more simply using `.retain()`",
    })
}

#[cfg(test)]
#[path = "tests/manual_retain.rs"]
mod tests;
