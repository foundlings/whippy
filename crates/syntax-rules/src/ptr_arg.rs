use ra_ap_syntax::{
    AstNode, SyntaxNode, ast,
    ast::{HasName},
};
use whippy_candidate::Candidate;

pub static LINT: whippy_levels::Lint<'static> = whippy_levels::Lint {
    name: "clippy::ptr_arg",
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
    let shadowed = root.descendants().any(|item| {
        ast::Struct::cast(item.clone())
            .and_then(|value| value.name())
            .is_some_and(|name| matches!(name.text(), "Vec" | "String"))
            || ast::Enum::cast(item.clone())
                .and_then(|value| value.name())
                .is_some_and(|name| matches!(name.text(), "Vec" | "String"))
            || ast::Union::cast(item.clone())
                .and_then(|value| value.name())
                .is_some_and(|name| matches!(name.text(), "Vec" | "String"))
            || ast::TypeAlias::cast(item)
                .and_then(|value| value.name())
                .is_some_and(|name| matches!(name.text(), "Vec" | "String"))
    });
    let imported_shadow = root.descendants().filter_map(ast::Use::cast).any(|item| {
        let text = item.syntax().text().to_string();
        (text.contains("Vec")
            && !(text.contains("std::vec::Vec") || text.contains("alloc::vec::Vec")))
            || (text.contains("String")
                && !(text.contains("std::string::String")
                    || text.contains("alloc::string::String")))
    });
    if shadowed || imported_shadow {
        return Vec::new();
    }
    function
        .param_list()
        .into_iter()
        .flat_map(|list| list.params())
        .filter_map(|parameter| {
            let ty = parameter.ty()?;
            let ast::Type::RefType(reference) = ty.clone() else {
                return None;
            };
            if reference.mut_token().is_some() {
                return None;
            }
            let ast::Type::PathType(path) = reference.ty()? else {
                return None;
            };
            let spelling = path.path()?.as_single_name_ref()?;
            let name = spelling.text();
            let binding = parameter
                .pat()
                .and_then(|pattern| ast::IdentPat::cast(pattern.syntax().clone()))
                .and_then(|pattern| pattern.name())?;
            if binding.text().starts_with('_') {
                return None;
            }
            if name == "String"
                && !function
                    .body()
                    .is_some_and(|body| string_uses_supported(&body, binding.text()))
            {
                return None;
            }
            let replacement = match name {
                "Vec" => "slice",
                "String" => "str",
                _ => return None,
            };
            Some(Candidate {
                lint: &LINT,
                range: ty.syntax().text_range(),
                message: if replacement == "slice" {
                    "`&Vec` argument should be a slice"
                } else {
                    "`&String` argument should be `&str`"
                },
            })
        })
        .collect()
}

fn string_uses_supported(body: &ast::BlockExpr, binding: &str) -> bool {
    for path in body.syntax().descendants().filter_map(ast::PathExpr::cast) {
        if !path
            .path()
            .and_then(|value| value.as_single_name_ref())
            .is_some_and(|name| name.text() == binding)
        {
            continue;
        }
        if path.syntax().ancestors().any(|ancestor| {
            ast::PrefixExpr::cast(ancestor)
                .is_some_and(|prefix| prefix.op_kind() == Some(ast::UnaryOp::Deref))
        }) {
            return false;
        }
        let Some(method) = path
            .syntax()
            .ancestors()
            .find_map(ast::MethodCallExpr::cast)
        else {
            return false;
        };
        if !method
            .receiver()
            .is_some_and(|receiver| receiver.syntax() == path.syntax())
            || !method.name_ref().is_some_and(|name| {
                matches!(
                    name.text(),
                    "as_bytes"
                        | "as_str"
                        | "bytes"
                        | "char_indices"
                        | "chars"
                        | "clone"
                        | "contains"
                        | "ends_with"
                        | "eq_ignore_ascii_case"
                        | "escape_debug"
                        | "escape_default"
                        | "find"
                        | "is_ascii"
                        | "is_empty"
                        | "len"
                        | "lines"
                        | "match_indices"
                        | "matches"
                        | "parse"
                        | "repeat"
                        | "replace"
                        | "replacen"
                        | "split"
                        | "split_at"
                        | "split_once"
                        | "starts_with"
                        | "strip_prefix"
                        | "strip_suffix"
                        | "to_ascii_lowercase"
                        | "to_ascii_uppercase"
                        | "to_lowercase"
                        | "to_string"
                        | "to_uppercase"
                        | "trim"
                        | "trim_end"
                        | "trim_start"
                )
            })
        {
            return false;
        }
    }
    true
}

#[path = "tests/ptr_arg.rs"]
#[cfg(test)]
mod tests;
