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
            if target.mut_token().is_some() {
                "`as` casting to make a const null pointer into a mutable null pointer"
            } else {
                "`as` casting to make a mutable null pointer into a const null pointer"
            }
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

/// Recover the written pointee without replacing aliases with resolved types.
pub fn null_edit(node: &SyntaxNode) -> Option<String> {
    use ast::HasGenericArgs;
    let input = if let Some(cast) = ast::CastExpr::cast(node.clone()) {
        cast.expr()?
    } else {
        ast::MethodCallExpr::cast(node.clone())?.receiver()?
    };
    let ast::Expr::CallExpr(call) = crate::pointer_site::ungroup(input)? else {
        return None;
    };
    let name = match crate::pointer_site::call_name(&call)?.text() {
        "null" => "null_mut",
        "null_mut" => "null",
        _ => return None,
    };
    let ast::Expr::PathExpr(path) = call.expr()? else {
        return None;
    };
    let generic = path.path()?.segment()?.generic_arg_list()?;
    let ast::GenericArg::TypeArg(arg) = generic.generic_args().next()? else {
        return None;
    };
    Some(format!("std::ptr::{name}::<{}>()", arg.ty()?.syntax()))
}
