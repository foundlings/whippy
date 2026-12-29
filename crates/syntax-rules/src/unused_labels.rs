//! A direct loop label is unused when its body has no matching break or continue.
use ra_ap_syntax::{AstNode, SyntaxNode, ast, ast::HasLoopBody};
use whippy_candidate::Candidate;
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "unused_labels",
    groups: &["unused"],
    default: Level::Warn,
};

fn target(node: &SyntaxNode) -> Option<ast::Lifetime> {
    ast::BreakExpr::cast(node.clone())
        .and_then(|item| item.lifetime())
        .or_else(|| ast::ContinueExpr::cast(node.clone()).and_then(|item| item.lifetime()))
}

#[must_use]
pub fn check(node: &SyntaxNode) -> Option<Candidate> {
    let (label, body) = if let Some(item) = ast::LoopExpr::cast(node.clone()) {
        (item.label()?, item.loop_body()?)
    } else if let Some(item) = ast::WhileExpr::cast(node.clone()) {
        (item.label()?, item.loop_body()?)
    } else {
        let item = ast::ForExpr::cast(node.clone())?;
        (item.label()?, item.loop_body()?)
    };
    let name = label.lifetime()?;
    if name.text().starts_with("'_") {
        return None;
    }
    if body
        .syntax()
        .descendants()
        .filter_map(|child| target(&child))
        .any(|target| target.text() == name.text())
    {
        return None;
    }
    Some(Candidate {
        lint: &LINT,
        range: label.syntax().text_range(),
        message: "unused label",
    })
}

#[cfg(test)]
#[path = "tests/unused_labels.rs"]
mod tests;
