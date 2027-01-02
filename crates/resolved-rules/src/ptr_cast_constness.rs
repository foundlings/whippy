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
        inferred_edit(node)?;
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

/// Build a constness method edit for the supported inferred pointer casts.
#[must_use]
pub fn inferred_edit(node: &SyntaxNode) -> Option<String> {
    let cast = ast::CastExpr::cast(node.clone())?;
    let ast::Type::PtrType(target) = cast.ty()? else {
        return None;
    };
    if !matches!(target.ty(), Some(ast::Type::InferType(_))) {
        return None;
    }
    let method = if target.mut_token().is_some() {
        "cast_mut"
    } else {
        "cast_const"
    };
    let operand = crate::pointer_site::ungroup(cast.expr()?)?;
    let source = match operand {
        ast::Expr::MacroExpr(macro_expr) => {
            let call = macro_expr.macro_call()?;
            let path = call.path()?.syntax().text().to_string();
            let from_mut = match path.as_str() {
                "std::ptr::addr_of_mut" | "core::ptr::addr_of_mut" => true,
                "std::ptr::addr_of" | "core::ptr::addr_of" => false,
                _ => return None,
            };
            if from_mut == target.mut_token().is_some() {
                return None;
            }
            let tree = call.token_tree()?;
            let mut tokens = tree
                .syntax()
                .children_with_tokens()
                .filter(|token| !token.kind().is_trivia());
            use ra_ap_syntax::SyntaxKind;
            for expected in [SyntaxKind::L_PAREN, SyntaxKind::IDENT, SyntaxKind::R_PAREN] {
                if tokens.next()?.kind() != expected {
                    return None;
                }
            }
            if tokens.next().is_some() {
                return None;
            }
            macro_expr.syntax().text().to_string()
        },
        ast::Expr::CastExpr(inner) => {
            let ast::Type::PtrType(inner_target) = inner.ty()? else {
                return None;
            };
            if !matches!(inner_target.ty(), Some(ast::Type::InferType(_))) {
                return None;
            }
            let declaration = cast.syntax().ancestors().find_map(ast::LetStmt::cast)?;
            if declaration.initializer()?.syntax() != cast.syntax() {
                return None;
            }
            let ast::Type::PtrType(declared_pointer) = declaration.ty()? else {
                return None;
            };
            if inner_target.mut_token().is_some() == target.mut_token().is_some()
                || declared_pointer.mut_token().is_some() != target.mut_token().is_some()
                || !matches!(inner.expr(), Some(ast::Expr::PathExpr(_)))
            {
                return None;
            }
            let declared_pointee = declared_pointer.ty()?;
            let ast::Type::PathType(path_type) = &declared_pointee else {
                return None;
            };
            let segment = path_type.path()?.segment()?;
            let ident = segment.name_ref()?;
            let primitive = ident.text();
            if !matches!(
                &*primitive,
                "bool"
                    | "char"
                    | "str"
                    | "i8"
                    | "i16"
                    | "i32"
                    | "i64"
                    | "i128"
                    | "isize"
                    | "u8"
                    | "u16"
                    | "u32"
                    | "u64"
                    | "u128"
                    | "usize"
                    | "f32"
                    | "f64"
            ) {
                return None;
            }
            let pointee = declared_pointee.syntax().text();
            let source = inner.expr()?.syntax().text();
            let pointer_kind = if inner_target.mut_token().is_some() {
                "*mut"
            } else {
                "*const"
            };
            return Some(format!("({source} as {pointer_kind} {pointee}).{method}()"));
        },
        _ => return None,
    };
    Some(format!("{source}.{method}()"))
}
