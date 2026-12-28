use ra_ap_syntax::{AstNode, SyntaxNode, ast};
use whippy_candidate::Candidate;

pub static LINT: whippy_levels::Lint<'static> = whippy_levels::Lint {
    name: "clippy::legacy_numeric_constants",
    groups: &["clippy::all", "clippy::default", "clippy::style"],
    default: whippy_levels::Level::Warn,
};

#[must_use]
pub fn check(node: &SyntaxNode) -> Option<Candidate> {
    let expression = ast::PathExpr::cast(node.clone())?;
    let path = expression.path()?;
    let segment = path.segment()?;
    let name_ref = segment.name_ref()?;
    let name = name_ref.text();
    let qualifier = path.qualifier()?.syntax().text().to_string();
    let primitive = qualifier.strip_prefix("std::")?;
    let deprecated = match primitive {
        "f32" | "f64" => matches!(
            name,
            "NAN"
                | "INFINITY"
                | "NEG_INFINITY"
                | "MAX"
                | "MIN"
                | "MIN_POSITIVE"
                | "EPSILON"
                | "RADIX"
                | "MANTISSA_DIGITS"
                | "DIGITS"
                | "MIN_EXP"
                | "MAX_EXP"
                | "MIN_10_EXP"
                | "MAX_10_EXP"
        ),
        "i8" | "i16" | "i32" | "i64" | "i128" | "isize" | "u8" | "u16" | "u32" | "u64" | "u128"
        | "usize" => {
            matches!(name, "MAX" | "MIN")
        },
        _ => false,
    };
    (deprecated && crate::msrv::supports_at(node, (1, 43))).then_some(Candidate {
        lint: &LINT,
        range: crate::item_span(&crate::literal_spelling::grouped(node))?,
        message: "usage of a legacy numeric constant",
    })
}

#[cfg(test)]
#[path = "tests/legacy_numeric_constants.rs"]
mod tests;
