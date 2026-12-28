use ra_ap_syntax::{AstNode, SyntaxNode, ast, ast::{HasArgList, HasName}};
use whippy_candidate::Candidate;

pub static LINT: whippy_levels::Lint<'static> = whippy_levels::Lint {
    name: "clippy::unnecessary_mut_passed",
    groups: &["clippy::default", "clippy::style"],
    default: whippy_levels::Level::Warn,
};

pub fn check(node: &SyntaxNode) -> Vec<Candidate> {
    let Some(call) = ast::CallExpr::cast(node.clone()) else { return Vec::new() };
    let Some(ast::Expr::PathExpr(callee)) = call.expr() else { return Vec::new() };
    let Some(name) = callee.path().and_then(|path| path.as_single_name_ref()) else { return Vec::new() };
    let Some(root) = node.ancestors().last() else { return Vec::new() };
    let Some(function) = root.descendants().filter_map(ast::Fn::cast).find(|function| function.name().is_some_and(|candidate| candidate.text() == name.text())) else { return Vec::new() };
    let Some(parameter) = function.param_list().and_then(|list| list.params().next()) else { return Vec::new() };
    let Some(parameter_type) = parameter.ty() else { return Vec::new() };
    let parameter_text = parameter_type.syntax().text().to_string();
    if !parameter_text.starts_with('&') || parameter_text.starts_with("&mut") { return Vec::new() }
    call.arg_list().into_iter().flat_map(|list| list.args()).filter_map(|argument| {
        let ast::Expr::RefExpr(reference) = argument.clone() else { return None };
        reference.mut_token().is_some().then_some(Candidate {
            lint: &LINT,
            range: argument.syntax().text_range(),
            message: format!("the function `{}` doesn't need a mutable reference", name.text()),
        })
    }).collect()
}

#[path = "tests/unnecessary_mut_passed.rs"]
#[cfg(test)]
mod tests;
