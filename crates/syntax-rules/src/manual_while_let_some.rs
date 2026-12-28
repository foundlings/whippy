//! Detect the written Vec `is_empty` plus `pop().unwrap()` loop shape.
use ra_ap_syntax::{AstNode, SyntaxNode, ast, ast::{HasLoopBody, HasName}};
use whippy_candidate::Candidate;
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint { name: "clippy::manual_while_let_some", groups: &["clippy::style", "clippy::default"], default: Level::Warn };

pub fn check(node: &SyntaxNode) -> Option<Candidate> {
    let loop_expr = ast::WhileExpr::cast(node.clone())?;
    let condition = loop_expr.condition()?.syntax().text().to_string();
    let receiver = condition.trim().strip_prefix("!")?.strip_suffix(".is_empty()")?.trim();
    if receiver.is_empty() { return None; }
    let function = node.ancestors().find_map(ast::Fn::cast)?;
    let recognized = function.param_list()?.params().any(|parameter| {
        let Some(pattern) = parameter.pat().and_then(|pat| ast::IdentPat::cast(pat.syntax().clone())) else { return false; };
        let Some(name) = pattern.name() else { return false; };
        parameter.ty().is_some_and(|ty| name.text() == receiver && ty.syntax().text().to_string().starts_with("Vec<"))
    });
    if !recognized { return None; }
    let body = loop_expr.loop_body()?.stmt_list()?;
    let first = body.statements().next()?;
    let statement = ast::LetStmt::cast(first.syntax().clone())?;
    let initializer = statement.initializer()?.syntax().text().to_string();
    if initializer.starts_with(&format!("{receiver}.pop().unwrap()"))
        || initializer.starts_with(&format!("{receiver}.pop().expect("))
    {
        return Some(Candidate { lint: &LINT, range: statement.syntax().text_range(), message: "you seem to be trying to pop elements from a `Vec` in a loop" });
    }
    None
}

#[cfg(test)]
#[path = "tests/manual_while_let_some.rs"]
mod tests;
