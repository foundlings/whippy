use ra_ap_syntax::ast::HasArgList;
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
    let lhs = assign.lhs()?;
    let receiver = match lhs {
        ast::Expr::PrefixExpr(deref) if deref.op_kind()? == ast::UnaryOp::Deref => deref.expr()?,
        expr @ (ast::Expr::PathExpr(_) | ast::Expr::FieldExpr(_)) => expr,
        _ => return None,
    };
    let ast::Expr::CallExpr(new_box) = assign.rhs()? else {
        return None;
    };
    if matches!(new_box.arg_list()?.args().next()?, ast::Expr::ArrayExpr(_)) {
        return None;
    }
    let ctor = new_box.expr()?;
    let ast::Expr::PathExpr(path) = ctor.clone() else {
        return None;
    };
    let written = path.path()?.segment()?.name_ref()?;
    let name = written.text();
    let mut site = Site::new(
        &LINT,
        node.text_range(),
        "replacing boxed content by allocating a new box",
    );
    site.box_type(receiver.syntax().text_range());
    match name {
        "new" => site.standard(ctor.syntax().text_range(), StandardItem::BoxNew),
        "default" => site.standard(ctor.syntax().text_range(), StandardItem::DefaultMethod),
        _ => return None,
    }
    Some(site)
}

#[cfg(test)]
#[path = "tests/replace_box.rs"]
mod tests;
