use ra_ap_syntax::{
    AstNode, SyntaxNode,
    ast::{self, HasArgList},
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

#[cfg(test)]
#[path = "tests/default_trait_access.rs"]
mod tests;
