//! Constness-only changes in explicitly written raw pointer casts.
use crate::pointer_site::Site;
use ra_ap_syntax::{AstNode, SyntaxNode, ast};
use whippy_evidence::PointerCheck;
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::ptr_cast_constness",
    groups: &["clippy::pedantic"],
    default: Level::Allow,
};

#[must_use]
pub fn lower(node: &SyntaxNode) -> Option<Site> {
    let cast = ast::CastExpr::cast(node.clone())?;
    let Some(ast::Type::PtrType(target)) = cast.ty() else {
        return None;
    };
    if matches!(target.ty(), Some(ast::Type::InferType(_))) {
        return None;
    }
    let operand = crate::pointer_site::ungroup(cast.expr()?)?;
    if let ast::Expr::CallExpr(call) = operand
        && crate::pointer_site::call_name(&call)
            .is_some_and(|name| matches!(name.text(), "null" | "null_mut"))
    {
        return None;
    }
    Site::new(
        node,
        &crate::ownership_site::grouped(node),
        PointerCheck::PointerConstnessCast,
        &LINT,
        "`as` casting between raw pointers while changing only its constness",
    )
    .with_minimum(node, (1, 65))
}

#[cfg(test)]
#[path = "tests/ptr_cast_constness.rs"]
mod tests;
