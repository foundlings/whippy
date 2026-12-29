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
    Site::new(
        node,
        node,
        PointerCheck::SameMutabilityCast,
        &LINT,
        "`as` casting between raw pointers without changing their constness",
    )
    .with_minimum(node, (1, 38))
}
