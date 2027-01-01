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

fn none_path(mut expr: ast::Expr) -> Option<ast::PathExpr> {
    loop {
        match crate::extraction::ungroup(expr)? {
            ast::Expr::RefExpr(reference) => expr = reference.expr()?,
            ast::Expr::PathExpr(path) => {
                return (path.path()?.as_single_name_ref()?.text() == "None").then_some(path);
            },
            _ => return None,
        }
    }
}

#[must_use]
pub fn lower(node: &SyntaxNode) -> Option<(Site, Option<String>)> {
    let binary = ast::BinExpr::cast(node.clone())?;
    let BinaryOp::CmpOp(CmpOp::Eq { negated }) = binary.op_kind()? else {
        return None;
    };
    let left = binary.lhs()?;
    let right = binary.rhs()?;
    let (option, none, literal) = match (none_path(left.clone()), none_path(right.clone())) {
        (Some(none), None) => (right, none, left),
        (None, Some(none)) => (left, none, right),
        _ => return None,
    };
    let mut proofs = vec![
        Proof::borrowed_option(&option),
        Proof::standard(&none, StandardItem::OptionNone),
    ];
    let receiver = match &option {
        ast::Expr::PrefixExpr(prefix)
            if prefix.op_kind() == Some(ast::UnaryOp::Deref)
                && matches!(literal, ast::Expr::RefExpr(_)) =>
        {
            let inner = prefix.expr()?;
            proofs.push(Proof::borrowed_option(&inner));
            inner
        },
        _ => option,
    };
    let method = if negated { "is_some" } else { "is_none" };
    let edit = matches!(
        receiver,
        ast::Expr::PathExpr(_)
            | ast::Expr::CallExpr(_)
            | ast::Expr::MethodCallExpr(_)
            | ast::Expr::FieldExpr(_)
    )
    .then(|| format!("{}.{method}()", receiver.syntax().text()));
    Some((
        Site::new(
            node,
            &LINT,
            "binary comparison to literal `Option::None`",
            proofs,
        ),
        edit,
    ))
}

#[cfg(test)]
#[path = "tests/partialeq_to_none.rs"]
mod tests;
