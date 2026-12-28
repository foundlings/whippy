//! Classify written expressions at the nearest enclosing execution boundary.
use ra_ap_syntax::{AstNode, SyntaxKind, SyntaxNode, ast};

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Evaluation {
    Runtime,
    Constant,
}

impl Evaluation {
    pub(crate) fn of(node: &SyntaxNode) -> Self {
        if in_constant_context(node) {
            Self::Constant
        } else {
            Self::Runtime
        }
    }
}

fn in_constant_context(node: &SyntaxNode) -> bool {
    for parent in node.ancestors().skip(1) {
        if matches!(
            parent.kind(),
            SyntaxKind::CONST
                | SyntaxKind::STATIC
                | SyntaxKind::CONST_ARG
                | SyntaxKind::ARRAY_TYPE
                | SyntaxKind::VARIANT
        ) || ast::BlockExpr::cast(parent.clone())
            .is_some_and(|block| block.const_token().is_some())
        {
            return true;
        }
        if let Some(array) = ast::ArrayExpr::cast(parent.clone())
            && let ast::ArrayExprKind::Repeat {
                repeat: Some(count),
                ..
            } = array.kind()
            && count
                .syntax()
                .text_range()
                .contains_range(node.text_range())
        {
            return true;
        }
        if let Some(function) = ast::Fn::cast(parent.clone()) {
            return function.const_token().is_some();
        }
        if let Some(closure) = ast::ClosureExpr::cast(parent) {
            return closure.const_token().is_some();
        }
    }
    false
}
