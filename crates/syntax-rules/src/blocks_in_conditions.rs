//! Statement-bearing blocks in direct conditions need to be lifted for clarity.
use ra_ap_syntax::{AstNode, SyntaxNode, ast};
use whippy_candidate::Candidate;
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::blocks_in_conditions",
    groups: &["clippy::default", "clippy::style"],
    default: Level::Warn,
};

#[must_use]
pub fn check(node: &SyntaxNode) -> Option<Candidate> {
    let block = ast::BlockExpr::cast(node.clone())?;
    if block.label().is_some() || block.unsafe_token().is_some() || block.const_token().is_some() {
        return None;
    }
    let parent = node.parent()?;
    let is_match = ast::MatchExpr::cast(parent.clone())
        .is_some_and(|item| item.expr().is_some_and(|expr| expr.syntax() == node));
    let direct = ast::IfExpr::cast(parent.clone())
        .is_some_and(|item| item.condition().is_some_and(|expr| expr.syntax() == node))
        || is_match;
    let has_statements = block.stmt_list()?.statements().next().is_some();
    let simple = !has_statements && block.stmt_list()?.tail_expr().is_some();
    let start = if has_statements {
        parent.text_range().start()
    } else {
        node.text_range().start()
    };
    direct
        .then_some(Candidate {
            lint: &LINT,
            range: ra_ap_syntax::TextRange::new(start, node.text_range().end()),
            message: if simple {
                "omit braces around single expression condition"
            } else {
                "complex block in a condition"
            },
        })
        .filter(|_| has_statements || simple)
}

#[cfg(test)]
#[path = "tests/blocks_in_conditions.rs"]
mod tests;
