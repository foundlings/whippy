//! Whole-number float literals do not need `floor`, `ceil`, or `round`.
use ra_ap_syntax::{AstNode, ast};
use whippy_candidate::Candidate;
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::unused_rounding",
    groups: &["clippy::nursery"],
    default: Level::Allow,
};

#[must_use]
pub fn check(call: &ast::MethodCallExpr) -> Option<(Candidate, String)> {
    let method = call.name_ref()?.text();
    let message = match method {
        "ceil" => "used the `ceil` method with a whole number float",
        "floor" => "used the `floor` method with a whole number float",
        "round" => "used the `round` method with a whole number float",
        _ => return None,
    };
    let ast::Expr::Literal(literal) = call.receiver()? else {
        return None;
    };
    let text = literal.syntax().text().to_string();
    if !is_whole_float(&text) {
        return None;
    }
    Some((
        Candidate {
            lint: &LINT,
            range: call.syntax().text_range(),
            message,
        },
        text,
    ))
}

fn is_whole_float(text: &str) -> bool {
    let numeric = text
        .strip_suffix("f32")
        .or_else(|| text.strip_suffix("f64"))
        .unwrap_or(text);
    let numeric = numeric
        .strip_suffix("f32")
        .or_else(|| numeric.strip_suffix("f64"))
        .unwrap_or(numeric)
        .replace('_', "");
    numeric
        .parse::<f64>()
        .is_ok_and(|value| value.is_finite() && value.fract() == 0.0)
}

#[cfg(test)]
#[path = "tests/unused_rounding.rs"]
mod tests;
