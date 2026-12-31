use ra_ap_syntax::{
    AstNode, NodeOrToken, SyntaxKind,
    ast::{self, HasName, HasVisibility},
};
use whippy_candidate::Candidate;
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::unused_self",
    groups: &["clippy::pedantic"],
    default: Level::Allow,
};

fn has_macro(body: &ast::BlockExpr) -> bool {
    body.syntax()
        .descendants()
        .any(|node| ast::MacroCall::can_cast(node.kind()) || ast::MacroExpr::can_cast(node.kind()))
}

fn uses_receiver(body: &ast::BlockExpr) -> bool {
    body.syntax()
        .descendants_with_tokens()
        .filter_map(NodeOrToken::into_token)
        .any(|token| token.kind() == SyntaxKind::SELF_KW)
}

fn public_nominal(node: &ra_ap_syntax::SyntaxNode, name: &str) -> Option<bool> {
    let structure = ast::Struct::cast(node.clone());
    if let Some(item) = structure {
        return item
            .name()
            .filter(|item_name| item_name.text() == name)
            .map(|_| {
                item.visibility().is_some_and(|visibility| {
                    visibility.pub_token().is_some() && visibility.visibility_inner().is_none()
                })
            });
    }
    let enumeration = ast::Enum::cast(node.clone());
    if let Some(item) = enumeration {
        return item
            .name()
            .filter(|item_name| item_name.text() == name)
            .map(|_| {
                item.visibility().is_some_and(|visibility| {
                    visibility.pub_token().is_some() && visibility.visibility_inner().is_none()
                })
            });
    }
    let union = ast::Union::cast(node.clone());
    if let Some(item) = union {
        return item
            .name()
            .filter(|item_name| item_name.text() == name)
            .map(|_| {
                item.visibility().is_some_and(|visibility| {
                    visibility.pub_token().is_some() && visibility.visibility_inner().is_none()
                })
            });
    }
    None
}

fn exported_type(root: &ra_ap_syntax::SyntaxNode, name: &str) -> Option<bool> {
    let mut found = false;
    for declaration in root
        .descendants()
        .filter_map(|node| public_nominal(&node, name))
    {
        found = true;
        if declaration {
            return Some(true);
        }
    }
    found.then_some(false)
}

fn exported_method(
    function: &ast::Fn,
    implementation: &ast::Impl,
    root: &ra_ap_syntax::SyntaxNode,
) -> bool {
    let Some(visibility) = function.visibility() else {
        return false;
    };
    if visibility.pub_token().is_none() || visibility.visibility_inner().is_some() {
        return false;
    }
    let Some(name) = implementation.self_ty().and_then(|ty| match ty {
        ast::Type::PathType(path) => path.path()?.as_single_name_ref(),
        _ => None,
    }) else {
        return true;
    };
    match exported_type(root, name.text()) {
        Some(is_public) => is_public,
        None => true,
    }
}

/// Checks a written private method in an inherent implementation.
#[must_use]
pub fn check(node: &ra_ap_syntax::SyntaxNode) -> Option<Candidate> {
    let function = ast::Fn::cast(node.clone())?;
    let parent = function.syntax().parent()?;
    let implementation = parent.parent().and_then(ast::Impl::cast)?;
    let root = function.syntax().ancestors().last()?;
    if implementation.trait_().is_some() || exported_method(&function, &implementation, &root) {
        return None;
    }
    let receiver = function.param_list()?.self_param()?;
    let body = function.body()?;
    if has_macro(&body) || uses_receiver(&body) {
        return None;
    }
    Some(Candidate {
        lint: &LINT,
        range: receiver.syntax().text_range(),
        message: "unused `self` argument",
    })
}

#[cfg(test)]
#[path = "tests/unused_self.rs"]
mod tests;
