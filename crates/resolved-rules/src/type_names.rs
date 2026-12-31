use ra_ap_syntax::{ast, AstNode, ast::HasName};
use std::collections::HashSet;

/// Collect possible local spellings before looking at uses, including forward aliases.
pub enum TypeNames {
    Explicit(HashSet<String>),
    Unknown,
}

impl TypeNames {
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

    pub(crate) fn may_be_alias(&self, name: &str) -> bool {
        match self {
            Self::Unknown => true,
            Self::Explicit(names) => names.contains(name),
        }
    }
}
