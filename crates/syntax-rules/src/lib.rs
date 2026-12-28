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

fn conditional(node: &SyntaxNode) -> bool {
    node.children().map_while(ast::Attr::cast).any(|attr| {
        matches!(
            attr.meta(),
            Some(ast::Meta::CfgMeta(_) | ast::Meta::CfgAttrMeta(_))
        )
    })
}

pub mod just_underscores_and_digits;
pub mod duplicate_underscore_argument;
pub mod let_with_type_underscore;
pub mod disallowed_names;
pub mod many_single_char_names;
pub mod redundant_pattern;

fn function_body(function: &ast::Fn) -> Option<ast::BlockExpr> {
    if let Some(owner) = function.syntax().parent().and_then(|list| list.parent())
        && ast::Trait::can_cast(owner.kind())
    {
        return None;
    }
    function.body()
}
