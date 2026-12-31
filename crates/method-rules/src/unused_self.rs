use ra_ap_syntax::{
    AstNode, NodeOrToken, SyntaxKind,
    ast::{self, HasVisibility},
};
use whippy_candidate::Candidate;
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::unused_self",
    groups: &["clippy::pedantic"],
    default: Level::Allow,
};

fn has_macro(body: &ast::BlockExpr) -> bool {
    body.syntax().descendants().any(|node| {
        ast::MacroCall::can_cast(node.kind()) || ast::MacroExpr::can_cast(node.kind())
    })
}

fn uses_receiver(body: &ast::BlockExpr) -> bool {
    body.syntax()
        .descendants_with_tokens()
        .filter_map(NodeOrToken::into_token)
        .any(|token| token.kind() == SyntaxKind::SELF_KW)
}

/// Checks a written private method in an inherent implementation.
#[must_use]
pub fn check(node: &ra_ap_syntax::SyntaxNode) -> Option<Candidate> {
    let function = ast::Fn::cast(node.clone())?;
    let parent = function.syntax().parent()?;
    let implementation = parent.parent().and_then(ast::Impl::cast)?;
    if implementation.trait_().is_some() || function.visibility().is_some() {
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
