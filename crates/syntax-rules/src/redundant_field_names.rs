//! A bare identifier matching its record field can use shorthand.
use crate::msrv::{self, Msrv};
use ra_ap_syntax::{
    AstNode, Direction, SyntaxKind, SyntaxNode, TextRange,
    ast::{self, HasGenericArgs},
};
use whippy_candidate::Candidate;
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::redundant_field_names",
    groups: &["clippy::style", "clippy::all"],
    default: Level::Warn,
};

fn identifier(name: &str) -> &str {
    name.strip_prefix("r#").unwrap_or(name)
}

/// A token prefilter only. Expansion determines whether this arm was selected.
#[must_use]
pub fn may_expand(definition: &SyntaxNode) -> bool {
    definition
        .descendants_with_tokens()
        .filter_map(ra_ap_syntax::NodeOrToken::into_token)
        .filter(|token| token.kind() == SyntaxKind::COLON)
        .any(|colon| {
            let neighbor = |direction| {
                colon
                    .siblings_with_tokens(direction)
                    .skip(1)
                    .find(|part| !part.kind().is_trivia())
                    .and_then(ra_ap_syntax::NodeOrToken::into_token)
                    .filter(|token| token.kind() == SyntaxKind::IDENT)
            };
            match (neighbor(Direction::Prev), neighbor(Direction::Next)) {
                (Some(key), Some(value)) => identifier(key.text()) == identifier(value.text()),
                _ => false,
            }
        })
}

fn candidate(range: TextRange) -> Candidate {
    Candidate {
        lint: &LINT,
        range,
        message: "redundant field names in struct initialization",
    }
}

#[must_use]
pub fn expanded(
    invocation: TextRange,
    field: &whippy_evidence::TemplateField,
) -> Option<Candidate> {
    (identifier(&field.name) == identifier(&field.binding)).then(|| candidate(invocation))
}

#[must_use]
pub fn check(node: &SyntaxNode) -> Option<Candidate> {
    let field = ast::RecordExprField::cast(node.clone())?;
    field.colon_token()?;
    let name = field.name_ref()?;
    let ast::Expr::PathExpr(value) = field.expr()? else {
        return None;
    };
    let path = value.path()?;
    let binding = path.as_single_name_ref()?;
    let segment = path.segment()?;
    if segment.coloncolon_token().is_some()
        || segment.generic_arg_list().is_some()
        || identifier(name.text()) != identifier(binding.text())
    {
        return None;
    }
    if let Some(function) = node.ancestors().find_map(ast::Fn::cast)
        && let Msrv::Explicit(major, minor) = msrv::local(&function)?
        && (major, minor) < (1, 17)
    {
        return None;
    }
    Some(candidate(node.text_range()))
}

#[cfg(test)]
#[path = "tests/redundant_field_names.rs"]
mod tests;
