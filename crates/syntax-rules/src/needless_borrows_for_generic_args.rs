use ra_ap_syntax::{AstNode, SyntaxNode, ast, ast::{HasName, HasGenericParams, HasTypeBounds, HasArgList}};
use whippy_candidate::Candidate;

pub static LINT: whippy_levels::Lint<'static> = whippy_levels::Lint {
    name: "clippy::needless_borrows_for_generic_args",
    groups: &["clippy::default", "clippy::style"],
    default: whippy_levels::Level::Warn,
};

pub fn check(node: &SyntaxNode) -> Vec<Candidate> {
    if let Some(method) = ast::MethodCallExpr::cast(node.clone()) {
        return command_arguments(&method, node);
    }
    let Some(call) = ast::CallExpr::cast(node.clone()) else { return Vec::new() };
    let Some(ast::Expr::PathExpr(callee)) = call.expr() else { return Vec::new() };
    let Some(name) = callee.path().and_then(|path| path.as_single_name_ref()) else { return Vec::new() };
    let Some(root) = node.ancestors().last() else { return Vec::new() };
    let Some(function) = root.descendants().filter_map(ast::Fn::cast).find(|function| function.name().is_some_and(|candidate| candidate.text() == name.text())) else { return Vec::new() };
    let copy_generic = function.generic_param_list().is_some_and(|parameters| parameters.generic_params().filter_map(|parameter| { let ast::GenericParam::TypeParam(parameter) = parameter else { return None }; Some(parameter) }).any(|parameter| parameter.type_bound_list().is_some_and(|bounds| bounds.bounds().any(|bound| bound.syntax().text().to_string().contains("Copy")))));
    if !copy_generic { return Vec::new() }
    call.arg_list().into_iter().flat_map(|list| list.args()).filter_map(|argument| {
        let ast::Expr::RefExpr(reference) = argument.clone() else { return None };
        if reference.mut_token().is_some() { return None }
        let value = reference.expr()?;
        let ast::Expr::PathExpr(path) = value else { return None };
        let value_name = path.path()?.as_single_name_ref()?.text();
        let simple_copy = root.descendants().filter_map(ast::Fn::cast).flat_map(|owner| owner.param_list().into_iter().flat_map(|list| list.params().collect::<Vec<_>>())).any(|parameter| {
            let binding_name = parameter.pat().and_then(|pat| ast::IdentPat::cast(pat.syntax().clone())).and_then(|binding| binding.name()).is_some_and(|binding| binding.text() == value_name);
            let ty = parameter.ty().map(|ty| ty.syntax().text().to_string());
            binding_name && ty.is_some_and(|text| matches!(text.as_str(), "i8" | "i16" | "i32" | "i64" | "u8" | "u16" | "u32" | "u64" | "bool" | "char"))
        });
        simple_copy.then_some(Candidate { lint: &LINT, range: argument.syntax().text_range(), message: "the borrowed expression implements the required traits" })
    }).collect()
}

fn command_arguments(method: &ast::MethodCallExpr, node: &SyntaxNode) -> Vec<Candidate> {
    if !method.name_ref().is_some_and(|name| name.text() == "args")
        || !method.receiver().is_some_and(|receiver| receiver.syntax().text().to_string().contains("Command::new"))
    {
        return Vec::new();
    }
    let Some(root) = node.ancestors().last() else { return Vec::new() };
    let standard_import = root.descendants().filter_map(ast::Use::cast).any(|item| {
        item.syntax().text().to_string().contains("std::process::Command")
    });
    if !standard_import { return Vec::new() }
    method.arg_list().into_iter().flat_map(|list| list.args()).filter_map(|argument| {
        let ast::Expr::RefExpr(reference) = argument.clone() else { return None };
        if reference.mut_token().is_some()
            || !reference.expr().is_some_and(|value| ast::ArrayExpr::can_cast(value.syntax().kind()))
        {
            return None;
        }
        Some(Candidate { lint: &LINT, range: argument.syntax().text_range(), message: "the borrowed expression implements the required traits" })
    }).collect()
}

#[path = "tests/needless_borrows_for_generic_args.rs"]
#[cfg(test)]
mod tests;
