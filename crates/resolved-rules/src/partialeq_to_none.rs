use crate::option_transform::{Proof, Site};
use ra_ap_syntax::{
    AstNode, SyntaxNode, ast,
    ast::{BinaryOp, CmpOp},
};
use whippy_evidence::StandardItem;
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::partialeq_to_none",
    groups: &["clippy::default", "clippy::style"],
    default: Level::Warn,
};

#[must_use]
pub fn lower(node: &SyntaxNode) -> Option<Site> {
    let binary = ast::BinExpr::cast(node.clone())?;
    if !matches!(binary.op_kind()?, BinaryOp::CmpOp(CmpOp::Eq { .. })) {
        return None;
    }
    let left = binary.lhs()?;
    let right = binary.rhs()?;
    let none_path = |expression: &ast::Expr| {
        let ast::Expr::PathExpr(path) = expression else {
            return None;
        };
        path.path()
            .and_then(|path| path.as_single_name_ref())
            .is_some_and(|name| name.text() == "None")
            .then_some(path.clone())
    };
    let (option, none) = match (none_path(&left), none_path(&right)) {
        (Some(none), None) => (right, none),
        (None, Some(none)) => (left, none),
        _ => return None,
    };
    Some(Site::new(
        node,
        &LINT,
        "binary comparison to literal `Option::None`",
        [
            Proof::option_type(&option),
            Proof::standard(&none, StandardItem::OptionNone),
        ],
    ))
}

#[cfg(test)]
#[path = "tests/partialeq_to_none.rs"]
mod tests;
