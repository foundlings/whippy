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

pub mod numeric_token;
pub mod digit_grouping;
pub mod mistyped_literal_suffixes;
pub mod mixed_case_hex_literals;
pub mod zero_prefixed_literal;
pub mod inconsistent_digit_grouping;
pub mod unusual_byte_groupings;
pub mod large_digit_groups;
pub mod unreadable_literal;
pub mod separated_literal_suffix;
pub mod unseparated_literal_suffix;
