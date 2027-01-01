//! Scoped visibility modifiers on written struct fields.
use ra_ap_syntax::{AstNode, SyntaxNode, ast, ast::HasVisibility};
use whippy_candidate::Candidate;
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::field_scoped_visibility_modifiers",
    groups: &["clippy::restriction"],
    default: Level::Allow,
};

#[must_use]
pub fn check(node: &SyntaxNode) -> Vec<Candidate> {
    let Some(structure) = ast::Struct::cast(node.clone()) else {
        return Vec::new();
    };
    let Some(fields) = structure.field_list() else {
        return Vec::new();
    };
    match fields {
        ast::FieldList::RecordFieldList(fields) => {
            fields.fields().filter_map(|member| field(&member)).collect()
        },
        ast::FieldList::TupleFieldList(fields) => {
            fields.fields().filter_map(|member| field(&member)).collect()
        },
    }
}

fn field(field: &impl HasVisibility) -> Option<Candidate> {
    let visibility = field.visibility()?;
    let inner = visibility.visibility_inner()?;
    let path = inner.path()?;
    let first_segment = path
        .syntax()
        .text()
        .to_string()
        .split("::")
        .next()
        .map(str::trim);
    if first_segment == Some("self") {
        return None;
    }
    Some(Candidate {
        lint: &LINT,
        range: visibility.syntax().text_range(),
        message: "scoped visibility modifier on a field",
    })
}

#[cfg(test)]
#[path = "tests/field_scoped_visibility_modifiers.rs"]
mod tests;
