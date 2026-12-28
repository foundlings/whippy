use ra_ap_syntax::{AstNode, AstToken, ast, ast::HasGenericParams, ast::HasName};

pub(crate) fn eligible(implementation: &ast::Impl, method: &ast::Fn) -> bool {
    if implementation.trait_().is_some()
        || method.name().is_none_or(|name| name.text() != "to_string")
        || method.unsafe_token().is_some()
        || method.generic_param_list().is_some()
        || method.body().is_none()
    {
        return false;
    }
    if method.abi().is_some_and(|abi| {
        abi.abi_string()
            .is_none_or(|text| text.syntax().text() != "\"Rust\"")
    }) {
        return false;
    }
    let Some(parameters) = method.param_list() else {
        return false;
    };
    parameters
        .self_param()
        .is_some_and(|receiver| receiver.ty().is_none())
        && parameters.params().next().is_none()
}
