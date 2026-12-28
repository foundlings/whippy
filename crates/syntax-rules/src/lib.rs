pub mod unsafe_code;
pub mod as_conversions;
pub mod collapsible_if;
mod msrv;
pub mod needless_lifetimes;
pub mod redundant_field_names;
pub mod redundant_semicolons;
pub mod while_true;
pub mod too_many_arguments;

use ra_ap_syntax::{AstNode, NodeOrToken, ast, SyntaxNode, TextRange};

fn item_span(node: &SyntaxNode) -> Option<TextRange> {
    let start = node
        .children_with_tokens()
        .find(|element| {
            !element.kind().is_trivia()
                && !ast::Attr::can_cast(element.kind())
                && !ast::DocComment::can_cast(element.kind())
        })?
        .text_range()
        .start();
    Some(TextRange::new(start, node.text_range().end()))
}
pub mod unfulfilled_lint_expectations;
pub mod unreachable_patterns;
pub mod match_overlapping_arm;
pub mod spellings;
pub mod dead_code;
pub mod unused_imports;
pub mod unused_variables;
pub mod unexpected_cfgs;

fn spelling(node: &SyntaxNode, expected: &[&str]) -> bool {
    let mut tokens = node
        .descendants_with_tokens()
        .filter_map(NodeOrToken::into_token)
        .filter(|token| !token.kind().is_trivia());
    expected
        .iter()
        .all(|part| tokens.next().is_some_and(|token| token.text() == *part))
        && tokens.next().is_none()
}
pub mod collapsible_else_if;
pub mod needless_else;
pub mod else_if_without_else;
pub mod if_not_else;
pub mod needless_bool;
pub mod bool_to_int_with_if;
pub mod empty_loop;
pub mod double_parens;

fn without_parens(mut expr: ast::Expr) -> Option<ast::Expr> {
    loop {
        if expr
            .syntax()
            .children()
            .any(|child| ast::Attr::can_cast(child.kind()))
        {
            return None;
        }
        let ast::Expr::ParenExpr(group) = expr else {
            return Some(expr);
        };
        group.r_paren_token()?;
        expr = group.expr()?;
    }
}

fn binds_pattern(branch: &ast::IfExpr) -> bool {
    branch.condition().is_none_or(|condition| {
        condition
            .syntax()
            .descendants()
            .any(|node| ast::LetExpr::can_cast(node.kind()))
    })
}
