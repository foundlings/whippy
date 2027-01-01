//! Constness-only changes in raw pointer casts and null constructors.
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
    let null_constructor = matches!(&operand, ast::Expr::CallExpr(call)
        if crate::pointer_site::call_name(call)
            .is_some_and(|name| matches!(name.text(), "null" | "null_mut")));
    Site::new(
        node,
        &crate::ownership_site::grouped(node),
        if null_constructor {
            PointerCheck::NullPointerConstnessCast
        } else {
            PointerCheck::PointerConstnessCast
        },
        &LINT,
        if null_constructor {
            "changing constness of a null pointer"
        } else {
            "`as` casting between raw pointers while changing only its constness"
        },
    )
    .with_minimum(node, (1, 65))
}

#[cfg(test)]
#[path = "tests/ptr_cast_constness.rs"]
mod tests;

#[must_use]
pub fn lower_null_method(node: &SyntaxNode) -> Option<Site> {
    let call = ast::MethodCallExpr::cast(node.clone())?;
    if !matches!(call.name_ref()?.text(), "cast_mut" | "cast_const") {
        return None;
    }
    let receiver = crate::pointer_site::ungroup(call.receiver()?)?;
    let ast::Expr::CallExpr(constructor) = receiver else {
        return None;
    };
    if !crate::pointer_site::call_name(&constructor)
        .is_some_and(|name| matches!(name.text(), "null" | "null_mut"))
    {
        return None;
    }
    Some(Site::new(
        node,
        node,
        PointerCheck::NullPointerConstnessCast,
        &LINT,
        "changing constness of a null pointer",
    ))
}
