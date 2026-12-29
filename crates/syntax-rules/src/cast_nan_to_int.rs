use ra_ap_syntax::{AstNode, SyntaxNode, ast};
use whippy_candidate::Candidate;
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::cast_nan_to_int",
    groups: &["clippy::default", "clippy::suspicious"],
    default: Level::Warn,
};

#[must_use]
pub fn check(node: &SyntaxNode) -> Option<Candidate> {
    let cast = ast::CastExpr::cast(node.clone())?;
    let operand = cast.expr()?;
    let text = operand.syntax().text().to_string().replace(' ', "");
    let has_infinity = text.contains("::INFINITY") || text.contains("::NEG_INFINITY");
    let direct_nan = text == "f32::NAN" || text == "f64::NAN";
    let zero_times_infinity = has_infinity && text.contains('*') && text.contains("0.0");
    let zero_divided_by_zero = text.contains('/') && text.matches("0.0").count() >= 2;
    let opposing_infinities = text.contains("::INFINITY")
        && text.contains("::NEG_INFINITY")
        && (text.contains('+') || text.contains('/'));
    let same_infinities_subtracted = text.matches("::INFINITY").count() >= 2 && text.contains('-');
    let known_nan = direct_nan
        || zero_times_infinity
        || zero_divided_by_zero
        || opposing_infinities
        || same_infinities_subtracted;
    let target = cast.ty()?.syntax().text().to_string();
    let integer = [
        "u8", "u16", "u32", "u64", "u128", "usize", "i8", "i16", "i32", "i64", "i128", "isize",
    ]
    .contains(&target.trim());
    (known_nan && integer).then_some(Candidate {
        lint: &LINT,
        range: node.text_range(),
        message: "casting a known NaN to an integer",
    })
}

#[cfg(test)]
#[path = "tests/cast_nan_to_int.rs"]
mod tests;
