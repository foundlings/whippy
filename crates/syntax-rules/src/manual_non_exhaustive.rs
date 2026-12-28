//! Private unit fields and hidden unit variants used as exhaustiveness markers.
use ra_ap_syntax::{
    AstNode, SyntaxNode,
    ast::{self, HasAttrs, HasName, HasVisibility},
};
use whippy_candidate::Candidate;
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::manual_non_exhaustive",
    groups: &["clippy::style", "clippy::all"],
    default: Level::Warn,
};

#[must_use]
pub fn check(node: &SyntaxNode) -> Option<Candidate> {
    if !ast::Struct::can_cast(node.kind()) && !ast::Enum::can_cast(node.kind()) {
        return None;
    }
    let matches = if let Some(structure) = ast::Struct::cast(node.clone()) {
        public(&structure)
            && !crate::has_cfg_attribute(structure.syntax())
            && match structure.field_list()? {
                ast::FieldList::RecordFieldList(fields) => {
                    marked(fields.fields().map(|field| field_kind(&field, field.ty())))
                },
                ast::FieldList::TupleFieldList(fields) => {
                    marked(fields.fields().map(|field| field_kind(&field, field.ty())))
                },
            }
    } else {
        let enumeration = ast::Enum::cast(node.clone())?;
        public(&enumeration)
            && !crate::has_cfg_attribute(enumeration.syntax())
            && !enumeration
                .attrs()
                .any(|attr| attr.simple_name().as_deref() == Some("non_exhaustive"))
            && hidden_variant(&enumeration)
    };
    if !matches || !externally_visible(node) {
        return None;
    }
    Some(Candidate {
        lint: &LINT,
        range: crate::item_span(node)?,
        message: "this seems like a manual implementation of the non-exhaustive pattern",
    })
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Field {
    Public,
    Marker,
    Other,
}

fn field_kind(field: &impl HasVisibility, ty: Option<ast::Type>) -> Field {
    if crate::has_cfg_attribute(field.syntax()) {
        Field::Other
    } else if public(field) {
        Field::Public
    } else if ty.is_some_and(|ty| crate::spelling(ty.syntax(), &["(", ")"])) {
        Field::Marker
    } else {
        Field::Other
    }
}

fn marked(mut fields: impl Iterator<Item = Field>) -> bool {
    let mut public = false;
    let mut marker = false;
    fields.all(|field| match field {
        Field::Public => {
            public = true;
            true
        },
        Field::Marker if !marker => {
            marker = true;
            true
        },
        Field::Marker | Field::Other => false,
    }) && public
        && marker
}

fn hidden_variant(enumeration: &ast::Enum) -> bool {
    let Some(variants) = enumeration.variant_list() else {
        return false;
    };
    let mut marker = None;
    let mut ordinary = false;
    for variant in variants.variants() {
        if crate::has_cfg_attribute(variant.syntax()) {
            return false;
        }
        if variant
            .attrs()
            .any(|attr| crate::spelling(attr.syntax(), &["#", "[", "doc", "(", "hidden", ")", "]"]))
        {
            if marker.is_some() || variant.field_list().is_some() {
                return false;
            }
            marker = variant.name();
        } else {
            ordinary = true;
        }
    }
    if let Some(marker) = marker.filter(|_| ordinary) {
        let name = marker.text();
        enumeration.syntax().ancestors().last().is_some_and(|root| {
            !root
                .descendants()
                .filter_map(ast::NameRef::cast)
                .any(|reference| reference.text() == name)
        })
    } else {
        false
    }
}

fn public(item: &impl HasVisibility) -> bool {
    item.visibility()
        .is_some_and(|vis| matches!(vis.kind(), ast::VisibilityKind::Pub))
}

fn externally_visible(node: &SyntaxNode) -> bool {
    node.ancestors().skip(1).all(|ancestor| {
        !ast::StmtList::can_cast(ancestor.kind())
            && ast::Module::cast(ancestor).is_none_or(|module| public(&module))
    })
}

#[cfg(test)]
#[path = "tests/manual_non_exhaustive.rs"]
mod tests;
