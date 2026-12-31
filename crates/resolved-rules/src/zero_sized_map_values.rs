use crate::ownership_site::Site;
use ra_ap_syntax::{AstNode, SyntaxNode, ast};
use whippy_evidence::Want;
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::zero_sized_map_values",
    groups: &["clippy::pedantic"],
    default: Level::Allow,
};

#[must_use]
pub fn lower(node: &SyntaxNode) -> Option<Site> {
    let target = if ast::PathType::can_cast(node.kind()) {
        node.clone()
    } else {
        let call = ast::CallExpr::cast(node.clone())?;
        let ast::Expr::PathExpr(callee) = call.expr()? else {
            return None;
        };
        callee.path()?.qualifier()?.syntax().clone()
    };
    if node
        .ancestors()
        .filter_map(ast::Impl::cast)
        .any(|item| item.trait_().is_some())
    {
        return None;
    }
    Some(Site::new(
        node,
        &target,
        &LINT,
        Want::ZeroSizedMapValue,
        "map with zero-sized value type",
    ))
}

#[cfg(test)]
#[path = "tests/zero_sized_map_values.rs"]
mod tests;
