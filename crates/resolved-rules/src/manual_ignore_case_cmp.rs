use crate::string_sites::{fact, range, Site};
use ra_ap_syntax::{
    AstNode, SyntaxNode,
    ast::{self, BinaryOp, CmpOp},
};
use whippy_evidence::StringFact;

pub static LINT: whippy_levels::Lint<'static> = whippy_levels::Lint {
    name: "clippy::manual_ignore_case_cmp",
    groups: &["clippy::perf", "clippy::all", "clippy::default"],
    default: whippy_levels::Level::Warn,
};

pub(crate) fn lower(node: &SyntaxNode) -> Option<Site> {
    let binary = ast::BinExpr::cast(node.clone())?;
    if !matches!(binary.op_kind()?, BinaryOp::CmpOp(CmpOp::Eq { .. })) {
        return None;
    }
    let left = ascii_case(binary.lhs()?)?;
    let right = ascii_case(binary.rhs()?)?;
    if left.1 != right.1 {
        return None;
    }
    Some(Site::new(
        &LINT,
        range(&binary),
        "manual case-insensitive ASCII comparison",
        [
            fact(&left.0, StringFact::StringOrStrMethod),
            fact(&right.0, StringFact::StringOrStrMethod),
        ],
    ))
}

fn ascii_case(expr: ast::Expr) -> Option<(ast::MethodCallExpr, String)> {
    let ast::Expr::MethodCallExpr(call) = expr else {
        return None;
    };
    let name = call.name_ref()?.text().to_string();
    matches!(name.as_str(), "to_ascii_lowercase" | "to_ascii_uppercase").then_some((call, name))
}

#[cfg(test)]
#[path = "tests/manual_ignore_case_cmp.rs"]
mod tests;
