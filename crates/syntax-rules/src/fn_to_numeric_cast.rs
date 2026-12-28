use ra_ap_syntax::{AstNode, SyntaxNode, ast};
use whippy_candidate::Candidate;
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::fn_to_numeric_cast",
    groups: &["clippy::default", "clippy::style"],
    default: Level::Warn,
};

#[must_use]
pub fn check(node: &SyntaxNode) -> Option<Candidate> {
    let cast = ast::CastExpr::cast(node.clone())?;
    let target = cast.ty()?.syntax().text().to_string();
    if !matches!(target.as_str(), "i64" | "u64" | "i128" | "u128") {
        return None;
    }
    crate::function_cast::known_function(node, &cast)?.then_some(Candidate {
        lint: &LINT,
        range: node.text_range(),
        message: "casting a function pointer to an integer",
    })
}

#[path = "tests/fn_to_numeric_cast.rs"]
#[cfg(test)]
mod tests;
