use crate::ownership_site::Site;
use ra_ap_syntax::ast::HasName;
use std::collections::HashSet;
use ra_ap_syntax::{AstNode, SyntaxNode, ast};
use whippy_evidence::Want;
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::zero_sized_map_values",
    groups: &["clippy::pedantic"],
    default: Level::Allow,
};

/// Collect possible local spellings before looking at uses, including forward aliases.
pub enum MapNames {
    Explicit(HashSet<String>),
    Unknown,
}

impl MapNames {
    #[must_use]
    pub fn collect(file: &ast::SourceFile) -> Self {
        let mut names = HashSet::new();
        for node in file.syntax().descendants() {
            if let Some(tree) = ast::UseTree::cast(node.clone()) {
                if tree.star_token().is_some() {
                    return Self::Unknown;
                }
                if let Some(rename) = tree.rename().and_then(|item| item.name()) {
                    names.insert(rename.text().to_string());
                } else if let Some(name) = tree
                    .path()
                    .and_then(|p| p.segment())
                    .and_then(|s| s.name_ref())
                {
                    names.insert(name.text().to_string());
                }
            } else if let Some(alias) = ast::TypeAlias::cast(node.clone()) {
                if let Some(name) = alias.name() {
                    names.insert(name.text().to_string());
                }
            } else if ast::MacroCall::can_cast(node.kind())
                && node.parent().is_some_and(|parent| {
                    ast::SourceFile::can_cast(parent.kind())
                        || ast::ItemList::can_cast(parent.kind())
                        || ast::StmtList::can_cast(parent.kind())
                })
            {
                return Self::Unknown;
            }
        }
        Self::Explicit(names)
    }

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
pub fn lower(node: &SyntaxNode, names: &MapNames) -> Option<Site> {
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
