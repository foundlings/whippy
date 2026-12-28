use ra_ap_syntax::{AstNode, SyntaxNode, ast, ast::HasName};
use whippy_candidate::Candidate;

pub static LINT: whippy_levels::Lint<'static> = whippy_levels::Lint {
    name: "clippy::owned_cow",
    groups: &["clippy::default", "clippy::style"],
    default: whippy_levels::Level::Warn,
};

pub fn check(node: &SyntaxNode) -> Vec<Candidate> {
    let Some(function) = ast::Fn::cast(node.clone()) else { return Vec::new() };
    let Some(root) = node.ancestors().last() else { return Vec::new() };
    let standard_import = root.descendants().filter_map(ast::Use::cast).any(|item| item.syntax().text().to_string().contains("std::borrow::Cow"));
    if !standard_import || root.descendants().any(|item| {
        ast::Struct::cast(item.clone()).and_then(|value| value.name()).is_some_and(|name| name.text() == "Cow")
            || ast::Enum::cast(item).and_then(|value| value.name()).is_some_and(|name| name.text() == "Cow")
    }) { return Vec::new() }
    function.param_list().into_iter().flat_map(|list| list.params()).filter_map(|parameter| {
        let ty = parameter.ty()?;
        let text = ty.syntax().text().to_string();
        if !text.contains("Cow") || !text.contains("String") { return None }
        let owned = ty.syntax().descendants().filter_map(ast::PathType::cast).find(|path| path.path().is_some_and(|value| value.as_single_name_ref().is_some_and(|name| name.text() == "String")))?;
        Some(Candidate { lint: &LINT, range: owned.syntax().text_range(), message: "needlessly owned Cow type" })
    }).collect()
}

#[path = "tests/owned_cow.rs"]
#[cfg(test)]
mod tests;
