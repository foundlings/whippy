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
    let mut matching = root
        .descendants()
        .filter_map(ast::Fn::cast)
        .filter(|function| function.name().is_some_and(|candidate| candidate.text() == name.text()));
    let Some(function) = matching.next() else { return Vec::new() };
    if matching.next().is_some() { return Vec::new() }
    let imported_name = format!("::{}", name.text());
    if root.descendants().filter_map(ast::Use::cast).any(|item| item.syntax().text().to_string().contains(&imported_name)) {
        return Vec::new();
    }
    if node.ancestors().find_map(ast::Fn::cast).and_then(|caller| caller.body()).is_some_and(|body| {
        body.syntax().descendants().filter_map(ast::IdentPat::cast).any(|binding| {
            binding.name().is_some_and(|binding_name| binding_name.text() == name.text())
        })
    }) { return Vec::new() }
    let parameters = function
        .param_list()
        .into_iter()
        .flat_map(|list| list.params())
        .collect::<Vec<_>>();
    let arguments = call
        .arg_list()
        .into_iter()
        .flat_map(|list| list.args())
        .collect::<Vec<_>>();
    parameters
        .into_iter()
        .zip(arguments)
        .filter_map(|(parameter, argument)| {
            let ast::Type::RefType(parameter_type) = parameter.ty()? else { return None };
            if parameter_type.mut_token().is_some() { return None }
            let ast::Expr::RefExpr(reference) = argument.clone() else { return None };
            reference.mut_token().is_some().then_some(Candidate {
                lint: &LINT,
                range: argument.syntax().text_range(),
                message: format!("the function `{}` doesn't need a mutable reference", name.text()),
            })
        })
        .collect()
}

#[path = "tests/unnecessary_mut_passed.rs"]
#[cfg(test)]
mod tests;
