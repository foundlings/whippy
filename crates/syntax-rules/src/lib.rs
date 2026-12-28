pub mod unsafe_code;
pub mod as_conversions;
pub mod collapsible_if;
mod msrv;
pub mod needless_lifetimes;
pub mod redundant_field_names;
pub mod redundant_semicolons;
pub mod while_true;
pub mod too_many_arguments;
pub mod suspicious_assignment_formatting;
pub mod suspicious_unary_op_formatting;
pub mod suspicious_else_formatting;
pub mod possible_missing_else;
pub mod possible_missing_comma;
pub mod empty_line_after_outer_attr;
pub mod empty_line_after_doc_comments;
pub mod attachment_gap;
pub mod operator_spacing;

use ra_ap_syntax::{AstNode, NodeOrToken, ast, SyntaxNode, TextRange, TextSize};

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

fn source_between(source: &str, start: TextSize, end: TextSize) -> Option<&str> {
    source.get(usize::from(start)..usize::from(end))
}
