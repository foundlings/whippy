use ra_ap_syntax::{AstNode, SyntaxNode, ast};
use whippy_candidate::Candidate;
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::fn_to_numeric_cast_with_truncation",
    groups: &["clippy::default", "clippy::style"],
    default: Level::Warn,
};

#[must_use]
pub fn check(node: &SyntaxNode) -> Option<Candidate> {
    let cast = ast::CastExpr::cast(node.clone())?;
    let target = cast.ty()?.syntax().text().to_string();
    if !matches!(target.as_str(), "i8" | "u8" | "i16" | "u16" | "i32" | "u32") {
        return None;
    }
    crate::function_cast::known_function(node, &cast)?.then_some(Candidate {
        lint: &LINT,
        range: node.text_range(),
        message: "casting a function pointer to an integer truncates the value",
    })
}

#[path = "tests/fn_to_numeric_cast_with_truncation.rs"]
#[cfg(test)]
mod tests;
