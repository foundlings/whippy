//! Identify a written constant context without inspecting the inferred expression type.
use ra_ap_syntax::{AstNode, SyntaxKind, SyntaxNode, ast};

pub(crate) fn contains(node: &SyntaxNode) -> bool {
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
        if let Some(function) = ast::Fn::cast(parent.clone()) {
            return function.const_token().is_some();
        }
        if let Some(closure) = ast::ClosureExpr::cast(parent.clone()) {
            return closure.const_token().is_some();
        }
        if let Some(array) = ast::ArrayExpr::cast(parent)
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
    }
    false
}
