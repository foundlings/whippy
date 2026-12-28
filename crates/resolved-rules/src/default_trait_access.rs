use ra_ap_syntax::{
    AstNode, SyntaxNode,
    ast::{self, HasArgList, HasName},
};
use whippy_evidence::Want;
use whippy_levels::{Level, Lint};
use crate::ownership_site::{Site, grouped, outside_group, ungroup};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::default_trait_access",
    groups: &["clippy::pedantic"],
    default: Level::Allow,
};

#[must_use]
pub fn lower(node: &SyntaxNode) -> Option<Site> {
    let call = ast::CallExpr::cast(node.clone())?;
    let ast::Expr::PathExpr(callee) = ungroup(call.expr()?)? else {
        return None;
    };
    let path = callee.path()?;
    if path.segment()?.name_ref()?.text() != "default"
        || path
            .qualifier()?
            .segments()
            .any(|segment| segment.type_anchor().is_some())
        || call.arg_list()?.args().next().is_some()
        || ast::RecordExprFieldList::can_cast(outside_group(node)?.kind())
        || immediately_reassigned(&call)
    {
        return None;
    }
    Some(Site::new(
        node,
        &grouped(node),
        &LINT,
        Want::DefaultTraitAccess,
        "calling `default` on the concrete type is more clear than this expression",
    ))
}

fn immediately_reassigned(call: &ast::CallExpr) -> bool {
    let Some(statement) = call
        .syntax()
        .ancestors()
        .skip(1)
        .find(|parent| !ast::ParenExpr::can_cast(parent.kind()))
        .and_then(ast::LetStmt::cast)
    else {
        return false;
    };
    let Some(ast::Pat::IdentPat(binding)) = statement.pat() else {
        return false;
    };
    let Some(name) = binding.name() else {
        return false;
    };
    let Some(assignment) = statement
        .syntax()
        .next_sibling()
        .and_then(ast::ExprStmt::cast)
        .and_then(|statement| statement.expr())
    else {
        return false;
    };
    let ast::Expr::BinExpr(assignment) = assignment else {
        return false;
    };
    if assignment.op_kind() != Some(ast::BinaryOp::Assignment { op: None }) {
        return false;
    }
    let Some(ast::Expr::FieldExpr(field)) = assignment.lhs() else {
        return false;
    };
    let Some(ast::Expr::PathExpr(base)) = field.expr() else {
        return false;
    };
    base.path()
        .and_then(|path| path.as_single_name_ref())
        .is_some_and(|base| base.text() == name.text())
}

#[cfg(test)]
#[path = "tests/default_trait_access.rs"]
mod tests;
