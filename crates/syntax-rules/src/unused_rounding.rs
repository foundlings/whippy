//! Whole-number float literals do not need `floor`, `ceil`, or `round`.
use ra_ap_syntax::{AstNode, ast, ast::HasArgList};
use whippy_candidate::Candidate;
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::unused_rounding",
    groups: &["clippy::nursery"],
    default: Level::Allow,
};

#[must_use]
pub fn check(call: &ast::MethodCallExpr) -> Option<(Candidate, String)> {
    if call.arg_list()?.args().next().is_some() {
        return None;
    }
    let method = call.name_ref()?;
    let message = match method.text() {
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
    let numeric = if let Some(value) = text
        .strip_suffix("f32")
        .or_else(|| text.strip_suffix("f64"))
    {
        value
    } else if text.contains(['.', 'e', 'E']) {
        text
    } else {
        return false;
    };
    let numeric = numeric.replace('_', "");
    numeric
        .parse::<f64>()
        .is_ok_and(|value| value.is_finite() && value.fract() == 0.0)
}

#[cfg(test)]
#[path = "tests/unused_rounding.rs"]
mod tests;
