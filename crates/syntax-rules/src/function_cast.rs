//! Recognize locally declared functions while excluding shadowing bindings.
use ra_ap_syntax::{AstNode, SyntaxNode, ast, ast::HasName};

pub(crate) fn known_function(node: &SyntaxNode, cast: &ast::CastExpr) -> Option<bool> {
    let ast::Expr::PathExpr(path) = cast.expr()? else {
        return None;
    };
    let name = path.path()?.as_single_name_ref()?.text().to_owned();
    if shadowed(node, &name) {
        return None;
    }
    let root = node.ancestors().last()?;
    let function = root
        .descendants()
        .filter_map(ast::Fn::cast)
        .any(|function| function.name().is_some_and(|item| item.text() == name));
    Some(
        function
            && !root.descendants().filter_map(ast::Enum::cast).any(|item| {
                item.variant_list()
                    .into_iter()
                    .flat_map(|list| list.variants())
                    .any(|variant| variant.name().is_some_and(|item| item.text() == name))
            }),
    )
}

fn shadowed(node: &SyntaxNode, name: &str) -> bool {
    let Some(function) = node.ancestors().find_map(ast::Fn::cast) else {
        return false;
    };
    let parameter_shadows = function
        .param_list()
        .into_iter()
        .flat_map(|list| list.params())
        .filter_map(|parameter| parameter.pat())
        .filter_map(|pattern| ast::IdentPat::cast(pattern.syntax().clone())?.name())
        .any(|binding| binding.text() == name);
    parameter_shadows
        || function.body().is_some_and(|body| {
            body.syntax()
                .descendants()
                .filter_map(ast::LetStmt::cast)
                .filter_map(|statement| statement.pat())
                .filter_map(|pattern| ast::IdentPat::cast(pattern.syntax().clone())?.name())
                .any(|binding| binding.text() == name)
        })
}
