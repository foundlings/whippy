pub mod unsafe_code;
pub mod as_conversions;
pub mod collapsible_if;
mod msrv;
pub mod needless_lifetimes;
pub mod redundant_field_names;
pub mod redundant_semicolons;
pub mod while_true;
pub mod too_many_arguments;

use ra_ap_syntax::{
    AstNode, NodeOrToken, SyntaxNode, SyntaxToken, TextRange,
    ast::{self, HasGenericArgs},
};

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

pub mod extra_unused_lifetimes;
pub mod multiple_bound_locations;
pub mod needless_arbitrary_self_type;
pub mod needless_maybe_sized;
pub mod redundant_static_lifetimes;
pub mod type_repetition_in_bounds;

fn plain_type_name(ty: &ast::Type) -> Option<SyntaxToken> {
    let ast::Type::PathType(path) = ty else {
        return None;
    };
    let path = path.path()?;
    let segment = path.segment()?;
    if path.qualifier().is_some()
        || path.coloncolon_token().is_some()
        || segment.generic_arg_list().is_some()
        || segment.parenthesized_arg_list().is_some()
    {
        return None;
    }
    let name = segment.name_ref()?;
    name.syntax().first_token()
}

fn identifier(token: &SyntaxToken) -> &str {
    let text = token.text();
    let name = text.strip_prefix('\'').unwrap_or(text);
    name.strip_prefix("r#").unwrap_or(name)
}

fn syntax_cast<N: AstNode>(node: &SyntaxNode) -> Option<N> {
    if N::can_cast(node.kind()) {
        N::cast(node.clone())
    } else {
        None
    }
}
