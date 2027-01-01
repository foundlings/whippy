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
    let is_equal = match binary.op_kind()? {
        BinaryOp::CmpOp(CmpOp::Eq { .. }) => true,
        BinaryOp::CmpOp(CmpOp::Ne { .. }) => false,
        _ => return None,
    };
    let left = binary.lhs()?;
    let right = binary.rhs()?;
    let none_path = |expression: &ast::Expr| {
        let mut current = expression.clone();
        loop {
            current = match crate::extraction::ungroup(current)? {
                ast::Expr::PathExpr(path) => {
                    let is_none = path.path().and_then(|path| path.as_single_name_ref())
                        .is_some_and(|name| name.text() == "None");
                    return is_none.then_some(path);
                }
                ast::Expr::PrefixExpr(prefix)
                    if prefix.op_kind() == Some(ast::UnaryOp::Ref) =>
                {
                    prefix.expr()?
                }
                _ => return None,
            };
        }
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
            Proof::borrowed_option(&option),
            Proof::standard(&none, StandardItem::OptionNone),
        ],
    ))
}

#[must_use]
pub fn replacement(node: &SyntaxNode) -> Option<String> {
    let binary = ast::BinExpr::cast(node.clone())?;
    let is_equal = match binary.op_kind()? {
        BinaryOp::CmpOp(CmpOp::Eq { .. }) => true,
        BinaryOp::CmpOp(CmpOp::Ne { .. }) => false,
        _ => return None,
    };
    let left = binary.lhs()?;
    let right = binary.rhs()?;
    let none_path = |expression: &ast::Expr| {
        let mut current = expression.clone();
        loop {
            current = match crate::extraction::ungroup(current)? {
                ast::Expr::PathExpr(path) => {
                    let is_none = path.path().and_then(|path| path.as_single_name_ref())
                        .is_some_and(|name| name.text() == "None");
                    return is_none.then_some(()).map(|()| path);
                }
                ast::Expr::PrefixExpr(prefix)
                    if prefix.op_kind() == Some(ast::UnaryOp::Ref) =>
                {
                    prefix.expr()?
                }
                _ => return None,
            };
        }
    };
    let option = match (none_path(&left), none_path(&right)) {
        (Some(_), None) => right,
        (None, Some(_)) => left,
        _ => return None,
    };
    Some(format!("({}).{}", option.syntax().text(), if is_equal { "is_none()" } else { "is_some()" }))
}

#[cfg(test)]
#[path = "tests/partialeq_to_none.rs"]
mod tests;
