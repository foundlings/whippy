use ra_ap_syntax::{AstNode, SyntaxNode, ast};
use whippy_evidence::Want;
use whippy_levels::{Level, Lint};
use crate::ownership_site::{Site, grouped, outside_group, ungroup};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::explicit_auto_deref",
    groups: &["clippy::complexity", "clippy::all"],
    default: Level::Warn,
};

#[must_use]
pub fn lower(node: &SyntaxNode) -> Option<Site> {
    let deref = if let Some(borrow) = ast::RefExpr::cast(node.clone()) {
        if borrow.raw_token().is_some() {
            return None;
        }
        let ast::Expr::PrefixExpr(deref) = ungroup(borrow.expr()?)? else {
            return None;
        };
        deref
    } else {
        let deref = ast::PrefixExpr::cast(node.clone())?;
        let parent = outside_group(node)?;
        if !ast::FieldExpr::can_cast(parent.kind())
            && !ast::ArgList::can_cast(parent.kind())
            && !ast::LetStmt::can_cast(parent.kind())
            && !ast::StmtList::can_cast(parent.kind())
            && !ast::ReturnExpr::can_cast(parent.kind())
        {
            return None;
        }
        deref
    };
    if deref.op_kind()? != ast::UnaryOp::Deref {
        return None;
    }
    let target = grouped(node);
    Some(Site::new(
        node,
        &target,
        &LINT,
        Want::ExplicitAutoDeref,
        "deref which would be done by auto-deref",
    ))
}

#[cfg(test)]
#[path = "tests/explicit_auto_deref.rs"]
mod tests;
