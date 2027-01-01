//! Mixed public and private fields in written structs.
use ra_ap_syntax::{
    AstNode, SyntaxNode, TextRange, ast,
    ast::{HasName, HasVisibility},
};
use whippy_candidate::Candidate;
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::partial_pub_fields",
    groups: &["clippy::restriction"],
    default: Level::Allow,
};

#[must_use]
pub fn check(node: &SyntaxNode) -> Option<Candidate> {
    let structure = ast::Struct::cast(node.clone())?;
    let fields = structure.field_list()?;
    let sites = match fields {
        ast::FieldList::RecordFieldList(fields) => fields
            .fields()
            .filter_map(|field| {
                if crate::pattern_sites::conditional(&field) {
                    None
                } else {
                    site(&field, field.name().map(|name| name.syntax().text_range()))
                }
            })
            .collect::<Vec<_>>(),
        ast::FieldList::TupleFieldList(fields) => fields
            .fields()
            .filter_map(|field| {
                if crate::pattern_sites::conditional(&field) {
                    None
                } else {
                    site(&field, field.ty().map(|ty| ty.syntax().text_range()))
                }
            })
            .collect::<Vec<_>>(),
    };
    let first = sites.first()?;
    let mismatch = sites
        .iter()
        .skip(1)
        .find(|candidate| candidate.is_public != first.is_public)?;
    Some(Candidate {
        lint: &LINT,
        range: mismatch.range,
        message: "mixed usage of pub and non-pub fields",
    })
}

struct FieldSite {
    is_public: bool,
    range: TextRange,
}

fn site(field: &(impl HasVisibility + AstNode), fallback: Option<TextRange>) -> Option<FieldSite> {
    let visibility = field.visibility();
    let is_public = visibility
        .as_ref()
        .is_some_and(|visibility| matches!(visibility.kind(), ast::VisibilityKind::Pub));
    let range = visibility
        .map(|visibility| visibility.syntax().text_range())
        .or_else(|| fallback.map(|range| TextRange::empty(range.start())))?;
    Some(FieldSite { is_public, range })
}

#[cfg(test)]
#[path = "tests/partial_pub_fields.rs"]
mod tests;
