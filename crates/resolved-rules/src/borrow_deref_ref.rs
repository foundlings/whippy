use ra_ap_syntax::{AstNode, SyntaxNode, ast};
use whippy_evidence::Want;
use whippy_levels::{Level, Lint};
use crate::ownership_site::{Site, grouped, ungroup};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::borrow_deref_ref",
    groups: &["clippy::complexity", "clippy::all"],
    default: Level::Warn,
};

#[must_use]
pub fn lower(node: &SyntaxNode) -> Option<Site> {
    let borrow = ast::RefExpr::cast(node.clone())?;
    if borrow.raw_token().is_some() || borrow.mut_token().is_some() {
        return None;
    }
    let ast::Expr::PrefixExpr(deref) = ungroup(borrow.expr()?)? else {
        return None;
    };
    if deref.op_kind()? != ast::UnaryOp::Deref {
        return None;
    }
    Some(Site::new(
        node,
        &grouped(node),
        &LINT,
        Want::BorrowDerefRef,
        "deref on an immutable reference",
    ))
}

#[cfg(test)]
#[path = "tests/borrow_deref_ref.rs"]
mod tests;
