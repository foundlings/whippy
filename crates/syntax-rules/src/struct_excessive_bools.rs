//! Structs with more than the default allowance of three boolean fields.
use ra_ap_syntax::{
    AstNode, SyntaxNode,
    ast::{self, HasAttrs},
};
use whippy_candidate::Candidate;
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::struct_excessive_bools",
    groups: &["clippy::pedantic"],
    default: Level::Allow,
};

#[must_use]
pub fn check(node: &SyntaxNode) -> Option<Candidate> {
    if !ast::Struct::can_cast(node.kind()) {
        return None;
    }
    let structure = ast::Struct::cast(node.clone())?;
    if structure
        .attrs()
        .any(|attr| matches!(attr.simple_name().as_deref(), Some("repr" | "cfg_attr")))
    {
        return None;
    }
    let count = match structure.field_list()? {
        ast::FieldList::RecordFieldList(fields) => fields
            .fields()
            .filter(|field| {
                !crate::has_cfg_attribute(field.syntax())
                    && field.ty().as_ref().is_some_and(boolean)
            })
            .take(4)
            .count(),
        ast::FieldList::TupleFieldList(fields) => fields
            .fields()
            .filter(|field| {
                !crate::has_cfg_attribute(field.syntax())
                    && field.ty().as_ref().is_some_and(boolean)
            })
            .take(4)
            .count(),
    };
    if count <= 3 {
        return None;
    }
    Some(Candidate {
        lint: &LINT,
        range: crate::item_span(node)?,
        message: "more than 3 bools in a struct",
    })
}

fn boolean(ty: &ast::Type) -> bool {
    crate::spelling(ty.syntax(), &["bool"])
        || ["core", "std"].into_iter().any(|library| {
            crate::spelling(ty.syntax(), &[library, "::", "primitive", "::", "bool"])
                || crate::spelling(
                    ty.syntax(),
                    &["::", library, "::", "primitive", "::", "bool"],
                )
        })
}

#[cfg(test)]
#[path = "tests/struct_excessive_bools.rs"]
mod tests;
