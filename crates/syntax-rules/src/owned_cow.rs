use ra_ap_syntax::{
    AstNode, SyntaxNode, ast,
    ast::{HasName},
};
use whippy_candidate::Candidate;

pub static LINT: whippy_levels::Lint<'static> = whippy_levels::Lint {
    name: "clippy::owned_cow",
    groups: &["clippy::default", "clippy::style"],
    default: whippy_levels::Level::Warn,
};

pub fn check(node: &SyntaxNode) -> Vec<Candidate> {
    let Some(function) = ast::Fn::cast(node.clone()) else {
        return Vec::new();
    };
    let Some(root) = node.ancestors().last() else {
        return Vec::new();
    };
    let imports = root
        .descendants()
        .filter_map(ast::Use::cast)
        .map(|item| item.syntax().text().to_string())
        .collect::<Vec<_>>();
    let standard_import = imports.iter().any(|text| text.contains("std::borrow::Cow"));
    let imported_shadow = imports.iter().any(|text| {
        (text.contains("Cow") && !text.contains("std::borrow::Cow"))
            || (text.contains("String")
                && !(text.contains("std::string::String")
                    || text.contains("alloc::string::String")))
    });
    if !standard_import
        || imported_shadow
        || root.descendants().any(|item| {
            ast::Struct::cast(item.clone())
                .and_then(|value| value.name())
                .is_some_and(|name| matches!(name.text(), "Cow" | "String"))
                || ast::Enum::cast(item.clone())
                    .and_then(|value| value.name())
                    .is_some_and(|name| matches!(name.text(), "Cow" | "String"))
                || ast::TypeAlias::cast(item)
                    .and_then(|value| value.name())
                    .is_some_and(|name| matches!(name.text(), "Cow" | "String"))
        })
    {
        return Vec::new();
    }
    function
        .param_list()
        .into_iter()
        .flat_map(|list| list.params())
        .filter_map(|parameter| {
            let ty = parameter.ty()?;
            let ast::Type::PathType(cow_type) = ty.clone() else {
                return None;
            };
            if !cow_type.path().is_some_and(|path| {
                path.as_single_name_ref()
                    .is_some_and(|name| name.text() == "Cow")
            }) {
                return None;
            }
            let owned = ty
                .syntax()
                .descendants()
                .filter_map(ast::PathType::cast)
                .find(|path| {
                    path.path().is_some_and(|value| {
                        value
                            .as_single_name_ref()
                            .is_some_and(|name| name.text() == "String")
                    })
                })?;
            Some(Candidate {
                lint: &LINT,
                range: owned.syntax().text_range(),
                message: "needlessly owned Cow type",
            })
        })
        .collect()
}

#[path = "tests/owned_cow.rs"]
#[cfg(test)]
mod tests;
