//! Record notation for tuple constructors without a base update.
use std::collections::BTreeSet;
use ra_ap_syntax::{
    AstNode, SyntaxNode,
    ast::{self, HasName},
};
use whippy_candidate::Candidate;
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::init_numbered_fields",
    groups: &["clippy::style", "clippy::all"],
    default: Level::Warn,
};

#[must_use]
pub fn check(node: &SyntaxNode) -> Option<Candidate> {
    if !ast::RecordExpr::can_cast(node.kind()) {
        return None;
    }
    let record = ast::RecordExpr::cast(node.clone())?;
    let fields = record.record_expr_field_list()?;
    if fields.dotdot_token().is_some() {
        return None;
    }
    let mut ordered = true;
    let mut independent = true;
    let mut indices = BTreeSet::new();
    for (position, field) in fields.fields().enumerate() {
        if crate::has_cfg_attribute(field.syntax()) {
            return None;
        }
        let index = field.name_ref()?.as_tuple_field()?;
        if !indices.insert(index) {
            return None;
        }
        ordered &= index == position;
        independent &= independent_value(field.expr()?);
    }
    let last = indices.last()?;
    if Some(*last) != indices.len().checked_sub(1) || !ordered && !independent {
        return None;
    }
    let constructor = record.path()?.segment()?.name_ref()?;
    let name = constructor.text();
    if node
        .ancestors()
        .last()?
        .descendants()
        .filter_map(ast::TypeAlias::cast)
        .any(|alias| alias.name().is_some_and(|name_ref| name_ref.text() == name))
    {
        return None;
    }
    Some(Candidate {
        lint: &LINT,
        range: node.text_range(),
        message: "used a field initializer for a tuple struct",
    })
}

fn independent_value(mut value: ast::Expr) -> bool {
    while let ast::Expr::ParenExpr(parenthesized) = value {
        let Some(inner) = parenthesized.expr() else {
            return false;
        };
        value = inner;
    }
    matches!(value, ast::Expr::Literal(_) | ast::Expr::PathExpr(_))
}

#[cfg(test)]
#[path = "tests/init_numbered_fields.rs"]
mod tests;
