//! Track a borrowed literal through a generic function into a sole opaque return.
use ra_ap_hir::ModuleDef;
use ra_ap_syntax::{AstNode, ast, ast::HasGenericArgs};

use crate::{
    extraction::{Sema, ungroup},
    implicit_clone::Conversion,
    iterator_argument::{named_bound, single_name},
};

pub(crate) fn check(
    sema: &Sema<'_>,
    conversion_call: &ast::MethodCallExpr,
    call: &ast::CallExpr,
    callee: &ast::Fn,
    parameter: &ast::Type,
    conversion: Conversion,
) -> Option<()> {
    if !matches!(conversion, Conversion::String | Conversion::Owned) {
        return None;
    }
    // The replacement must be valid beyond the enclosing function invocation.
    let ast::Expr::Literal(literal) = ungroup(conversion_call.receiver()?)? else {
        return None;
    };
    if !matches!(literal.kind(), ast::LiteralKind::String(_)) {
        return None;
    }
    let ast::Expr::PathExpr(path) = call.expr()? else {
        return None;
    };
    if path
        .syntax()
        .descendants()
        .filter_map(ast::PathSegment::cast)
        .any(|segment| segment.generic_arg_list().is_some())
    {
        return None;
    }
    let returned = single_name(&callee.ret_type()?.ty()?)?;
    if returned.text() != single_name(parameter)?.text() {
        return None;
    }
    let bound = named_bound(callee, parameter, Some(&returned))?;
    as_ref_str(sema, &bound)?;

    let owner = call.syntax().ancestors().find_map(ast::Fn::cast)?;
    let body = owner.body()?;
    if ungroup(body.tail_expr()?)?.syntax() != call.syntax()
        || body.syntax().descendants().any(|node| {
            ast::ReturnExpr::can_cast(node.kind()) || ast::TryExpr::can_cast(node.kind())
        })
    {
        return None;
    }
    let ast::Type::ImplTraitType(opaque) = owner.ret_type()?.ty()? else {
        return None;
    };
    let mut bounds = opaque.type_bound_list()?.bounds();
    let bound = bounds.next()?;
    if bounds.next().is_some() {
        return None;
    }
    as_ref_str(sema, &bound)
}

fn as_ref_str(sema: &Sema<'_>, bound: &ast::TypeBound) -> Option<()> {
    let ast::Type::PathType(path) = bound.ty()? else {
        return None;
    };
    let path = path.path()?;
    let trait_ = sema.resolve_trait(&path)?;
    if crate::definition::builtin_path(sema.db, ModuleDef::Trait(trait_)).as_deref()
        != Some("convert::AsRef")
    {
        return None;
    }
    let mut args = path.segment()?.generic_arg_list()?.generic_args();
    let ast::GenericArg::TypeArg(target) = args.next()? else {
        return None;
    };
    let target = sema.resolve_type(&target.ty()?)?;
    (args.next().is_none() && target.is_str()).then_some(())
}
