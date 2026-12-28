use ra_ap_syntax::{AstNode, SyntaxNode, ast};
use whippy_candidate::Candidate;
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint { name: "clippy::cast_nan_to_int", groups: &["clippy::default", "clippy::suspicious"], default: Level::Warn };

pub fn check(node: &SyntaxNode) -> Option<Candidate> {
    let cast = ast::CastExpr::cast(node.clone())?;
    let operand = cast.expr()?;
    let text = operand.syntax().text().to_string().replace(' ', "");
    let known_nan = ["f32::NAN", "f64::NAN"].iter().any(|name| text == *name);
    let target = cast.ty()?.syntax().text().to_string();
    let integer = ["u8", "u16", "u32", "u64", "u128", "usize", "i8", "i16", "i32", "i64", "i128", "isize"]
        .contains(&target.trim());
    (known_nan && integer).then_some(Candidate { lint: &LINT, range: node.text_range(), message: "casting a known NaN to an integer" })
}

#[cfg(test)]
#[path = "tests/cast_nan_to_int.rs"]
mod tests;
