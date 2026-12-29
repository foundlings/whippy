//! Same-mutability casts between raw pointer types.
use crate::pointer_site::Site;
use ra_ap_syntax::{AstNode, SyntaxNode, ast};
use whippy_evidence::PointerCheck;
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::ptr_as_ptr",
    groups: &["clippy::pedantic"],
    default: Level::Allow,
};

#[must_use]
pub fn lower(node: &SyntaxNode) -> Option<Site> {
    let cast = ast::CastExpr::cast(node.clone())?;
    if !matches!(
        cast.ty(),
        Some(ast::Type::PtrType(_) | ast::Type::InferType(_))
    ) {
        return None;
    }
    let grouped = node
        .ancestors()
        .skip(1)
        .take_while(|parent| ast::ParenExpr::can_cast(parent.kind()))
        .last();
    Site::new(
        node,
        grouped.as_ref().unwrap_or(node),
        PointerCheck::SameMutabilityCast,
        &LINT,
        "`as` casting between raw pointers without changing their constness",
    )
    .with_minimum(node, (1, 38))
}

#[cfg(test)]
#[path = "tests/ptr_as_ptr.rs"]
mod tests;
