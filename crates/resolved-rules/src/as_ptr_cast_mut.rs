//! Mutable casts of pointers returned by standard collection `as_ptr` methods.
use crate::pointer_site::Site;
use ra_ap_syntax::{AstNode, SyntaxNode, ast};
use whippy_evidence::PointerCheck;
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::as_ptr_cast_mut",
    groups: &["clippy::nursery"],
    default: Level::Allow,
};

#[must_use]
pub fn lower(node: &SyntaxNode) -> Option<Site> {
    let cast = ast::CastExpr::cast(node.clone())?;
    let Some(ast::Type::PtrType(target)) = cast.ty() else {
        return None;
    };
    if target.mut_token().is_none() {
        return None;
    }
    let ast::Expr::MethodCallExpr(call) = crate::pointer_site::ungroup(cast.expr()?)? else {
        return None;
    };
    if call.name_ref()?.text() != "as_ptr" {
        return None;
    }
    Some(Site::new(
        node,
        &crate::ownership_site::grouped(node),
        PointerCheck::StandardAsPtrCastMut,
        &LINT,
        "casting the result of `as_ptr` to a mutable pointer",
    ))
}

#[cfg(test)]
#[path = "tests/as_ptr_cast_mut.rs"]
mod tests;
