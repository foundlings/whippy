//! Numeric casts of primitive min/max method items that look like constants.
use ra_ap_syntax::{AstNode, SyntaxNode};
use whippy_candidate::Candidate;
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::confusing_method_to_numeric_cast",
    groups: &["clippy::default", "clippy::suspicious", "clippy::all"],
    default: Level::Warn,
};

#[must_use]
pub fn check(node: &SyntaxNode) -> Option<Candidate> {
    let cast = ra_ap_syntax::ast::CastExpr::cast(node.clone())?;
    let expression = cast.expr()?.syntax().text().to_string();
    let target = cast.ty()?.syntax().text().to_string();
    let mut segments = expression.split("::");
    let primitive = segments.next()?;
    let method = segments.next()?;
    if segments.next().is_some()
        || !matches!(
            primitive,
            "u8" | "u16"
                | "u32"
                | "u64"
                | "u128"
                | "usize"
                | "i8"
                | "i16"
                | "i32"
                | "i64"
                | "i128"
                | "isize"
                | "f32"
                | "f64"
        )
        || !matches!(
            method,
            "min" | "max" | "minimum" | "maximum" | "min_value" | "max_value"
        )
        || !matches!(
            target.as_str(),
            "u8" | "u16"
                | "u32"
                | "u64"
                | "u128"
                | "usize"
                | "i8"
                | "i16"
                | "i32"
                | "i64"
                | "i128"
                | "isize"
        )
    {
        return None;
    }
    Some(Candidate {
        lint: &LINT,
        range: node.text_range(),
        message: "casting a primitive min/max method to a number likely intended its associated constant",
    })
}

#[cfg(test)]
#[path = "tests/confusing_method_to_numeric_cast.rs"]
mod tests;
