use crate::extraction::Site;
use ra_ap_syntax::{AstNode, NodeOrToken, SyntaxNode, SyntaxToken, TextRange, ast};
use whippy_evidence::{Span, Want};

pub static LINT: whippy_levels::Lint<'static> = whippy_levels::Lint {
    name: "clippy::panicking_unwrap",
    groups: &["clippy::all", "clippy::correctness", "clippy::default"],
    default: whippy_levels::Level::Deny,
};

#[must_use]
pub fn lower(call: &ast::MethodCallExpr) -> Option<Site> {
    (matches!(call.name_ref()?.text(), "unwrap" | "expect" | "unwrap_err")
        && call
            .syntax()
            .ancestors()
            .any(|node| ast::IfExpr::can_cast(node.kind())))
    .then(|| {
        Site::new(
            call,
            call.syntax(),
            &LINT,
            Want::PanickingExtraction,
            if matches!(call.receiver(), Some(ast::Expr::FieldExpr(_)))
                && call.name_ref().is_some_and(|name| name.text() == "unwrap")
            {
                "this call to `unwrap()` will always panic"
            } else {
                "this call will always panic because of the variant checked by the condition"
            },
        )
    })
}

fn tokens(tree: &ast::TokenTree) -> Vec<SyntaxToken> {
    tree.syntax()
        .descendants_with_tokens()
        .filter_map(NodeOrToken::into_token)
        .filter(|token| !token.kind().is_trivia())
        .collect()
}

fn span(range: TextRange) -> Span {
    Span {
        start: u32::from(range.start()),
        end: u32::from(range.end()),
    }
}

pub fn lower_macro(node: &SyntaxNode) -> Vec<Site> {
    let Some(call) = ast::MacroCall::cast(node.clone()) else {
        return Vec::new();
    };
    let Some(tree) = call.token_tree() else {
        return Vec::new();
    };
    if call
        .syntax()
        .ancestors()
        .skip(1)
        .any(|ancestor| ast::MacroCall::can_cast(ancestor.kind()))
    {
        return Vec::new();
    }
    let Some(block) = call.syntax().ancestors().find_map(ast::BlockExpr::cast) else {
        return Vec::new();
    };
    let Some(branch) = block.syntax().parent().and_then(ast::IfExpr::cast) else {
        return Vec::new();
    };
    if branch.then_branch().as_ref() != Some(&block)
        && !matches!(branch.else_branch(), Some(ast::ElseBranch::Block(other)) if other == block)
    {
        return Vec::new();
    }
    let Some(condition) = branch.condition().and_then(crate::extraction::ungroup) else {
        return Vec::new();
    };
    let test = match condition {
        ast::Expr::MethodCallExpr(test) => Some(test),
        ast::Expr::PrefixExpr(prefix) if prefix.op_kind() == Some(ast::UnaryOp::Not) => prefix
            .expr()
            .and_then(crate::extraction::ungroup)
            .and_then(|expr| match expr {
                ast::Expr::MethodCallExpr(test) => Some(test),
                _ => None,
            }),
        _ => None,
    };
    if !test
        .and_then(|test| test.name_ref())
        .is_some_and(|name| matches!(name.text(), "is_some" | "is_none" | "is_ok" | "is_err"))
    {
        return Vec::new();
    }
    let tokens = tokens(&tree);
    tokens
        .windows(5)
        .enumerate()
        .filter_map(|(index, part)| {
            let [receiver, dot, method, left, right] = part else {
                return None;
            };
            let previous = index
                .checked_sub(1)
                .and_then(|previous| tokens.get(previous));
            let nested = receiver
                .parent_ancestors()
                .filter_map(ast::MacroCall::cast)
                .skip(1)
                .next()
                .is_some();
            if dot.text() != "."
                || method.text() != "unwrap"
                || left.text() != "("
                || right.text() != ")"
                || receiver.text() == "self"
                || nested
                || previous.is_some_and(|token| matches!(token.text(), "." | ":" | "]"))
            {
                return None;
            }
            let start = receiver.text_range().start();
            let end = right.text_range().end();
            let range = TextRange::new(start, end);
            Some(Site::macro_argument(
                call.syntax(),
                range,
                &LINT,
                Want::PanickingMacroUnwrap(span(range)),
                "this call to `unwrap()` will always panic",
            ))
        })
        .collect()
}

#[cfg(test)]
#[path = "tests/panicking_unwrap.rs"]
mod tests;
