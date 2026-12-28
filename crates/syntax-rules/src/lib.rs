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

pub mod items_after_statements;
pub mod items_after_test_module;
pub mod manual_non_exhaustive;
pub mod partialeq_ne_impl;
pub mod struct_excessive_bools;
pub mod init_numbered_fields;
pub mod trailing_empty_array;

fn is_test_cfg(attr: &ast::Attr) -> bool {
    spelling(attr.syntax(), &["#", "[", "cfg", "(", "test", ")", "]"])
}

fn has_cfg_attribute(node: &SyntaxNode) -> bool {
    node.children().filter_map(ast::Attr::cast).any(|attr| {
        matches!(attr.simple_name().as_deref(), Some("cfg" | "cfg_attr"))
    })
}
