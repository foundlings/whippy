use crate::ownership_site::Site;
use crate::type_names::TypeNames;

use ra_ap_syntax::{AstNode, SyntaxNode, ast};
use whippy_evidence::Want;
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::zero_sized_map_values",
    groups: &["clippy::pedantic"],
    default: Level::Allow,
};

impl TypeNames {
    fn possible(&self, path: &ast::Path) -> bool {
        let Self::Explicit(names) = self else {
            return true;
        };
        if path.qualifier().is_some() {
            return true;
        }
        let Some(name) = path.segment().and_then(|s| s.name_ref()) else {
            return true;
        };
        matches!(name.text(), "HashMap" | "BTreeMap" | "Self") || names.contains(name.text())
    }
}

#[must_use]
pub fn lower(node: &SyntaxNode, names: &TypeNames) -> Option<Site> {
    let target = if let Some(ty) = ast::PathType::cast(node.clone()) {
        if !names.possible(&ty.path()?) {
            return None;
        }
        node.clone()
    } else {
        let call = ast::CallExpr::cast(node.clone())?;
        let ast::Expr::PathExpr(callee) = call.expr()? else {
            return None;
        };
        let qualifier = callee.path()?.qualifier()?;
        if !names.possible(&qualifier) {
            return None;
        }
        qualifier.syntax().clone()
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
