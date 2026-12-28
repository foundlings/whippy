//! Shared written signature details for method and attribute checks.

use ra_ap_syntax::{
    AstNode, NodeOrToken, SyntaxNode, TextRange, TextSize,
    ast::{self, HasVisibility},
};

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Receiver {
    Value,
    Shared,
    Mutable,
}

#[must_use]
pub fn receiver(parameter: &ast::SelfParam) -> Option<Receiver> {
    if parameter.ty().is_some() {
        return None;
    }
    use ast::SelfParamKind;
    match parameter.kind() {
        SelfParamKind::Owned => Some(Receiver::Value),
        SelfParamKind::Ref => Some(Receiver::Shared),
        SelfParamKind::MutRef => Some(Receiver::Mutable),
    }
}

#[must_use]
pub fn only_receiver(function: &ast::Fn) -> Option<Receiver> {
    let parameters = function.param_list()?;
    if parameters.params().next().is_some() {
        return None;
    }
    receiver(&parameters.self_param()?)
}

#[must_use]
pub fn header(function: &ast::Fn) -> Option<TextRange> {
    let start = crate::item_span(function.syntax())?.start();
    let end = function
        .ret_type()
        .map(|output| output.syntax().text_range().end())
        .or_else(|| Some(function.param_list()?.syntax().text_range().end()))?;
    Some(TextRange::new(start, end))
}

#[must_use]
pub fn output(function: &ast::Fn) -> Option<ast::Type> {
    function.ret_type()?.ty()
}

#[must_use]
pub fn exportable(item: &impl HasVisibility) -> bool {
    item.visibility()
        .is_some_and(|visibility| matches!(visibility.kind(), ast::VisibilityKind::Pub))
        && item.syntax().ancestors().skip(1).all(|ancestor| {
            ast::Module::cast(ancestor).is_none_or(|module| {
                module
                    .visibility()
                    .is_some_and(|visibility| matches!(visibility.kind(), ast::VisibilityKind::Pub))
            })
        })
}

#[must_use]
pub fn base_path(ty: &ast::Type) -> Option<ast::Path> {
    let ast::Type::PathType(path) = ty else {
        return None;
    };
    path.path()
}

#[must_use]
pub fn bare_name(ty: &ast::Type) -> Option<String> {
    Some(base_path(ty)?.as_single_name_ref()?.text().to_string())
}

pub fn arguments(path: &ast::Path) -> impl Iterator<Item = ast::Type> {
    use ast::HasGenericArgs;
    path.segment()
        .and_then(|segment| segment.generic_arg_list())
        .into_iter()
        .flat_map(|arguments| arguments.generic_args())
        .filter_map(|arg| match arg {
            ast::GenericArg::TypeArg(ty) => ty.ty(),
            ast::GenericArg::AssocTypeArg(_)
            | ast::GenericArg::ConstArg(_)
            | ast::GenericArg::LifetimeArg(_) => None,
        })
}

#[must_use]
pub fn builtin_integer(name: &str) -> bool {
    matches!(
        name,
        "u8" | "u16"
            | "u32"
            | "u64"
            | "u128"
            | "usize"
            | "i8"
            | "i16"
            | "i32"
            | "i64"
            | "i128"
            | "isize"
    )
}

#[must_use]
pub fn same_tokens(left: &SyntaxNode, right: &SyntaxNode) -> bool {
    fn tokens(node: &SyntaxNode) -> impl Iterator<Item = ra_ap_syntax::SyntaxToken> {
        node.descendants_with_tokens()
            .filter_map(NodeOrToken::into_token)
            .filter(|token| !token.kind().is_trivia())
    }
    tokens(left)
        .map(|token| token.text().to_owned())
        .eq(tokens(right).map(|token| token.text().to_owned()))
}

#[must_use]
pub fn scope(node: &SyntaxNode) -> Option<TextSize> {
    Some(node.parent()?.text_range().start())
}
