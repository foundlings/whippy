use ra_ap_syntax::{
    AstNode,
    ast::{self},
};
use whippy_evidence::StandardItem;
use crate::memory_init::Site;
pub static LINT: whippy_levels::Lint<'static> = whippy_levels::Lint {
    name: "clippy::replace_box",
    groups: &["clippy::perf", "clippy::all", "clippy::default"],
    default: whippy_levels::Level::Warn,
};
#[must_use]
pub fn lower(node: &ra_ap_syntax::SyntaxNode) -> Option<Site> {
    let ast::Expr::BinExpr(assign) = ast::Expr::cast(node.clone())? else {
        return None;
    };
    if assign.op_kind()? != (ast::BinaryOp::Assignment { op: None }) {
        return None;
    }
    let ast::Expr::PrefixExpr(deref) = assign.lhs()? else {
        return None;
    };
    if deref.op_kind()? != ast::UnaryOp::Deref {
        return None;
    }
    let ast::Expr::CallExpr(new_box) = assign.rhs()? else {
        return None;
    };
    let ctor = new_box.expr()?;
    let ast::Expr::PathExpr(path) = ctor.clone() else {
        return None;
    };
    if path.path()?.segment()?.name_ref()?.text() != "new" {
        return None;
    }
    let receiver = deref.expr()?;
    let mut site = Site::new(
        &LINT,
        node.text_range(),
        "replacing boxed content by allocating a new box",
    );
    site.standard(ctor.syntax().text_range(), StandardItem::BoxNew);
    site.box_type(receiver.syntax().text_range());
    Some(site)
}

#[cfg(test)]
#[path = "tests/replace_box.rs"]
mod tests;
