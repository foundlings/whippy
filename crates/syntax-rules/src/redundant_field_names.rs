//! A bare identifier matching its record field can use shorthand.
use crate::msrv::{self, Msrv};
use ra_ap_syntax::{
    AstNode, SyntaxNode,
    ast::{self, HasGenericArgs},
};
use whippy_candidate::Candidate;
use whippy_levels::{Level, Lint};

static LINT: Lint<'static> = Lint {
    name: "clippy::redundant_field_names",
    groups: &["clippy::style", "clippy::all"],
    default: Level::Warn,
};

fn identifier(name: &str) -> &str {
    name.strip_prefix("r#").unwrap_or(name)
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
    Some(Candidate {
        lint: &LINT,
        range: node.text_range(),
        message: "redundant field names in struct initialization",
    })
}

#[cfg(test)]
#[path = "tests/redundant_field_names.rs"]
mod tests;
