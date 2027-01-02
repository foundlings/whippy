use ra_ap_hir::{CallableKind, Local, ModuleDef, PathResolution};
use ra_ap_syntax::{SourceFile, ast, ast::HasArgList};
use whippy_evidence::{Answer, Reason, Span};

use crate::{
    answer::node,
    extraction::{self, Sema},
};

pub fn of(sema: &Sema<'_>, source: &SourceFile, span: Span) -> Result<Answer, Reason> {
    let assignment = node::<ast::BinExpr>(source, span).ok_or(Reason::NoNode)?;
    let lhs = extraction::ungroup(assignment.lhs().ok_or(Reason::NoNode)?).ok_or(Reason::NoNode)?;
    let rhs = extraction::ungroup(assignment.rhs().ok_or(Reason::NoNode)?).ok_or(Reason::NoNode)?;
    let (function, source_expr) = match &rhs {
        ast::Expr::MethodCallExpr(call)
            if call
                .name_ref()
                .is_some_and(|name| name.text() == "to_owned")
                && call
                    .arg_list()
                    .is_some_and(|args| args.args().next().is_none()) =>
        {
            (
                sema.resolve_method_call(call).ok_or(Reason::Unresolved)?,
                call.receiver().ok_or(Reason::NoNode)?,
            )
        },
        ast::Expr::CallExpr(call) => {
            let mut args = call.arg_list().ok_or(Reason::NoNode)?.args();
            let argument = args.next().ok_or(Reason::NoNode)?;
            if args.next().is_some() {
                return Ok(Answer::Holds(false));
            }
            let callable = sema
                .resolve_expr_as_callable(&call.expr().ok_or(Reason::NoNode)?)
                .ok_or(Reason::Unresolved)?;
            let CallableKind::Function(function) = callable.kind() else {
                return Ok(Answer::Holds(false));
            };
            (function, argument)
        },
        _ => return Ok(Answer::Holds(false)),
    };
    if function.name(sema.db).as_str() != "to_owned"
        || !crate::definition::builtin_trait_method(sema.db, function, "borrow::ToOwned")
    {
        return Ok(Answer::Holds(false));
    }
    let Some(source_local) = path_local(sema, &source_expr) else {
        return Ok(Answer::Holds(false));
    };
    let Some(destination) = target_local(sema, &lhs) else {
        return Ok(Answer::Holds(false));
    };
    if !source_local.is_param(sema.db)
        || !destination.is_param(sema.db)
        || source_local == destination
    {
        return Ok(Answer::Holds(false));
    }
    let source_ty = sema
        .type_of_expr(&source_expr)
        .ok_or(Reason::UnknownType)?
        .original;
    let target_ty = sema.type_of_expr(&lhs).ok_or(Reason::UnknownType)?.original;
    if source_ty.contains_unknown() || target_ty.contains_unknown() {
        return Err(Reason::UnknownType);
    }
    let standard_str = source_ty
        .as_reference()
        .is_some_and(|(inner, _)| inner.is_str());
    let standard_string = target_ty.as_adt().is_some_and(|adt| {
        crate::definition::builtin_path(sema.db, ModuleDef::Adt(adt)).as_deref()
            == Some("string::String")
    });
    let writable = match &lhs {
        ast::Expr::PathExpr(_) => destination.is_mut(sema.db),
        ast::Expr::PrefixExpr(prefix) if prefix.op_kind() == Some(ast::UnaryOp::Deref) => {
            destination.ty(sema.db).is_mutable_reference()
        },
        _ => false,
    };
    Ok(Answer::Holds(standard_str && standard_string && writable))
}

fn path_local<'db>(sema: &Sema<'db>, expression: &ast::Expr) -> Option<Local<'db>> {
    let ast::Expr::PathExpr(path) = extraction::ungroup(expression.clone())? else {
        return None;
    };
    match sema.resolve_path(&path.path()?)? {
        PathResolution::Local(local) => Some(local),
        PathResolution::Def(_)
        | PathResolution::TypeParam(_)
        | PathResolution::ConstParam(_)
        | PathResolution::SelfType(_)
        | PathResolution::BuiltinAttr(_)
        | PathResolution::ToolModule(_)
        | PathResolution::DeriveHelper(_) => None,
    }
}

fn target_local<'db>(sema: &Sema<'db>, lhs: &ast::Expr) -> Option<Local<'db>> {
    match lhs {
        ast::Expr::PathExpr(_) => path_local(sema, lhs),
        ast::Expr::PrefixExpr(prefix) if prefix.op_kind() == Some(ast::UnaryOp::Deref) => {
            let mut target = prefix.expr()?;
            loop {
                match target {
                    ast::Expr::PrefixExpr(ref inner)
                        if inner.op_kind() == Some(ast::UnaryOp::Deref) =>
                    {
                        target = inner.expr()?
                    },
                    _ => return path_local(sema, &target),
                }
            }
        },
        _ => None,
    }
}
