use ra_ap_syntax::{
    AstNode, SyntaxNode, TextRange,
    ast::{self, HasGenericParams, HasName},
};
use whippy_candidate::Candidate;
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::empty_structs_with_brackets",
    groups: &["clippy::restriction"],
    default: Level::Allow,
};

#[must_use]
pub fn check(node: &SyntaxNode) -> Option<Candidate> {
    let item = ast::Struct::cast(node.clone())?;
    match item.field_list()? {
        ast::FieldList::RecordFieldList(list) if list.fields().next().is_none() => {},
        ast::FieldList::TupleFieldList(list) if list.fields().next().is_none() => {},
        ast::FieldList::RecordFieldList(_) | ast::FieldList::TupleFieldList(_) => return None,
    }
    let start = if let Some(clause) = item.where_clause() {
        clause.syntax().text_range().end()
    } else if let Some(generics) = item.generic_param_list() {
        generics.syntax().text_range().end()
    } else {
        item.name()?.syntax().text_range().end()
    };
    Some(Candidate {
        lint: &LINT,
        range: TextRange::new(start, node.text_range().end()),
        message: "found empty brackets on struct declaration",
    })
}

#[cfg(test)]
#[path = "tests/empty_structs_with_brackets.rs"]
mod tests;
