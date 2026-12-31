use ra_ap_syntax::{
    AstNode, SyntaxNode, ast,
    ast::{HasName, HasVisibility},
};
use whippy_candidate::Candidate;
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::enum_glob_use",
    groups: &["clippy::pedantic"],
    default: Level::Allow,
};

/// Check private written enum-variant globs with a supported, explicit enum path.
#[must_use]
pub fn collect(root: &SyntaxNode) -> Vec<Candidate> {
    let enums: Vec<(String, Vec<String>)> = root
        .children()
        .filter_map(ast::Enum::cast)
        .filter_map(|enumeration| {
            let name = enumeration.name()?.text().to_string();
            let variants = enumeration
                .variant_list()?
                .variants()
                .filter_map(|variant| variant.name())
                .map(|name| name.text().to_string())
                .collect();
            Some((name, variants))
        })
        .collect();
    root.descendants()
        .filter_map(ast::UseTree::cast)
        .filter(|tree| tree.use_tree_list().is_none() && tree.star_token().is_some())
        .filter_map(|tree| {
            let item = tree.syntax().ancestors().find_map(ast::Use::cast)?;
            if item.visibility().is_some() {
                return None;
            }
            let target = tree.path()?.syntax().text().to_string();
            let ordering = matches!(
                target.as_str(),
                "std::cmp::Ordering" | "core::cmp::Ordering"
            );
            let enumeration = if let Some(name) = target.strip_prefix("self::") {
                if item
                    .syntax()
                    .parent()
                    .is_some_and(|parent| ast::SourceFile::can_cast(parent.kind()))
                {
                    enums.iter().find(|(candidate, _)| candidate == name)
                } else {
                    None
                }
            } else {
                target
                    .strip_prefix("crate::")
                    .and_then(|name| enums.iter().find(|(candidate, _)| candidate == name))
            };
            if !ordering && enumeration.is_none() {
                return None;
            }
            let enum_name = target.rsplit("::").next()?;
            let scope = item.syntax().parent()?;
            let explicit_variants: Vec<String> = scope
                .children()
                .filter_map(ast::Use::cast)
                .filter_map(|import| import.use_tree())
                .filter(|candidate| {
                    candidate.use_tree_list().is_none()
                        && candidate.star_token().is_none()
                        && candidate.rename().is_none()
                })
                .filter_map(|candidate| candidate.path())
                .filter_map(|path| {
                    let path = path.syntax().text().to_string();
                    let (imported_enum, variant) = path.rsplit_once("::")?;
                    let same_enum = imported_enum == target
                        || imported_enum == enum_name
                        || imported_enum.strip_prefix("self::") == Some(enum_name)
                        || imported_enum.strip_prefix("crate::") == Some(enum_name);
                    same_enum.then(|| variant.to_owned())
                })
                .collect();
            let used = scope
                .descendants()
                .filter_map(ast::NameRef::cast)
                .any(|name| {
                    let name_is_variant = if ordering {
                        matches!(name.text(), "Less" | "Equal" | "Greater")
                    } else {
                        enumeration.is_some_and(|(_, variants)| {
                            variants.iter().any(|variant| variant == name.text())
                        })
                    };
                    name_is_variant
                        && !name
                            .syntax()
                            .ancestors()
                            .take_while(|node| node != &scope)
                            .any(|node| ast::Module::can_cast(node.kind()))
                        && !explicit_variants
                            .iter()
                            .any(|variant| variant == name.text())
                        && !name
                            .syntax()
                            .ancestors()
                            .any(|ancestor| ast::Use::can_cast(ancestor.kind()))
                });
            used.then_some(Candidate {
                lint: &LINT,
                range: tree.syntax().text_range(),
                message: "usage of wildcard import for enum variants",
            })
        })
        .collect()
}

#[cfg(test)]
#[path = "tests/enum_glob_use.rs"]
mod tests;
