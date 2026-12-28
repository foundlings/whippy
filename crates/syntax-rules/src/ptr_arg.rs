use ra_ap_syntax::{AstNode, SyntaxNode, ast, ast::HasArgList};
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
            || ast::TypeAlias::cast(item).and_then(|value| value.name()).is_some_and(|name| matches!(name.text(), "Vec" | "String"))
    });
    if shadowed { return Vec::new() }
    function.param_list().into_iter().flat_map(|list| list.params()).filter_map(|parameter| {
        let ty = parameter.ty()?;
        let text = ty.syntax().text().to_string();
        let replacement = if text.starts_with("&Vec<") { Some("slice") } else if text == "&String" { Some("str") } else { None }?;
        Some(Candidate { lint: &LINT, range: ty.syntax().text_range(), message: if replacement == "slice" { "`&Vec` argument should be a slice" } else { "`&String` argument should be `&str`" } })
    }).collect()
}

#[path = "tests/ptr_arg.rs"]
#[cfg(test)]
mod tests;
