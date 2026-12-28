use crate::option_transform::{Proof, Site};
use ra_ap_syntax::{AstNode, SyntaxNode, ast, ast::HasName};
use whippy_evidence::StandardItem;
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::cmp_owned",
    groups: &["clippy::default", "clippy::perf"],
    default: Level::Warn,
};

#[must_use]
pub fn lower(node: &SyntaxNode) -> Vec<Site> {
    let Some(binary) = ast::BinExpr::cast(node.clone()) else {
        return Vec::new();
    };
    if !matches!(binary.op_kind(), Some(ast::BinaryOp::CmpOp(_))) {
        return Vec::new();
    }
    let Some(left) = binary.lhs() else {
        return Vec::new();
    };
    let Some(right) = binary.rhs() else {
        return Vec::new();
    };
    [(&left, &right), (&right, &left)]
        .into_iter()
        .filter_map(|(owned, other)| {
            if !matches!(other, ast::Expr::Literal(literal) if literal.syntax().text().to_string().starts_with('"')) {
                return None;
            }
            let ast::Expr::MethodCallExpr(call) = owned else {
                return None;
            };
            let item = match call.name_ref()?.text() {
                "to_owned" => StandardItem::ToOwned,
                "to_string" => StandardItem::ToString,
                _ => return None,
            };
            if call.arg_list()?.args().next().is_some() {
                return None;
            }
            Some(Site::new(
                call.syntax(),
                &LINT,
                "this creates an owned instance just for comparison",
                [Proof::standard(&call, item), Proof::owned_comparison(&call, other)],
            ))
        })
        .collect()
}

#[cfg(test)]
#[path = "tests/cmp_owned.rs"]
mod tests;
