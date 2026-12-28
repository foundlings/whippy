use ra_ap_syntax::{AstNode, SyntaxNode, ast, ast::{HasArgList, HasName}};
use whippy_candidate::Candidate;

pub static LINT: whippy_levels::Lint<'static> = whippy_levels::Lint {
    name: "clippy::ptr_arg",
    groups: &["clippy::default", "clippy::style"],
    default: whippy_levels::Level::Warn,
};

pub fn check(node: &SyntaxNode) -> Vec<Candidate> {
    let Some(function) = ast::Fn::cast(node.clone()) else { return Vec::new() };
    let Some(root) = node.ancestors().last() else { return Vec::new() };
    let shadowed = root.descendants().any(|item| {
        ast::Struct::cast(item.clone()).and_then(|value| value.name()).is_some_and(|name| matches!(name.text(), "Vec" | "String"))
            || ast::Enum::cast(item.clone()).and_then(|value| value.name()).is_some_and(|name| matches!(name.text(), "Vec" | "String"))
            || ast::Union::cast(item.clone()).and_then(|value| value.name()).is_some_and(|name| matches!(name.text(), "Vec" | "String"))
            || ast::TypeAlias::cast(item).and_then(|value| value.name()).is_some_and(|name| matches!(name.text(), "Vec" | "String"))
    });
    let imported_shadow = root.descendants().filter_map(ast::Use::cast).any(|item| {
        let text = item.syntax().text().to_string();
        (text.contains("Vec") && !(text.contains("std::vec::Vec") || text.contains("alloc::vec::Vec")))
            || (text.contains("String") && !(text.contains("std::string::String") || text.contains("alloc::string::String")))
    });
    if shadowed || imported_shadow { return Vec::new() }
    function.param_list().into_iter().flat_map(|list| list.params()).filter_map(|parameter| {
        let ty = parameter.ty()?;
        let ast::Type::RefType(reference) = ty.clone() else { return None };
        if reference.mut_token().is_some() { return None }
        let ast::Type::PathType(path) = reference.ty()? else { return None };
        let name = path.path()?.as_single_name_ref()?.text();
        if parameter.pat().and_then(|pattern| ast::IdentPat::cast(pattern.syntax().clone())).and_then(|binding| binding.name()).is_some_and(|binding| {
            function.body().is_some_and(|body| {
                body.syntax().descendants().filter_map(ast::MethodCallExpr::cast).any(|method| {
                    method.name_ref().is_some_and(|method_name| method_name.text() == "capacity")
                        && method.receiver().is_some_and(|receiver| receiver.syntax().text().to_string() == binding.text())
                })
            })
        }) { return None }
        let replacement = match name {
            "Vec" => "slice",
            "String" => "str",
            _ => return None,
        };
        Some(Candidate {
            lint: &LINT,
            range: ty.syntax().text_range(),
            message: if replacement == "slice" { "`&Vec` argument should be a slice" } else { "`&String` argument should be `&str`" },
        })
    }).collect()
}

#[path = "tests/ptr_arg.rs"]
#[cfg(test)]
mod tests;
