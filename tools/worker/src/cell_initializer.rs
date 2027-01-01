//! Prove a standard Cell occurs on the active written initializer path.
use ra_ap_hir::{
    Adt, AsAssocItem, AssocItemContainer, Const, Function, ModuleDef, PathResolution, StructKind,
};
use ra_ap_syntax::{SourceFile, ast, ast::HasArgList};
use whippy_evidence::{Answer, Reason, Span};

use crate::{answer::node, definition::builtin_path, extraction::Sema};

pub(crate) fn of(sema: &Sema<'_>, source: &SourceFile, span: Span) -> Result<Answer, Reason> {
    let expression = node::<ast::Expr>(source, span).ok_or(Reason::NoNode)?;
    active(sema, expression, &mut 48).map(Answer::Holds)
}

fn active(sema: &Sema<'_>, expression: ast::Expr, remaining: &mut u16) -> Result<bool, Reason> {
    let Some(next) = remaining.checked_sub(1) else {
        return Err(Reason::Unresolved);
    };
    *remaining = next;
    if let ast::Expr::ParenExpr(paren) = expression {
        return match paren.expr() {
            Some(inner) => active(sema, inner, remaining),
            None => Err(Reason::Unresolved),
        };
    }
    if let ast::Expr::BlockExpr(block) = expression {
        let Some(list) = block.stmt_list() else {
            return Ok(false);
        };
        return match list.tail_expr() {
            Some(tail) => active(sema, tail, remaining),
            None => Ok(false),
        };
    }
    if matches!(&expression, ast::Expr::RecordExpr(_)) {
        let ty = sema
            .type_of_expr(&expression)
            .ok_or(Reason::UnknownType)?
            .original;
        if !matches!(ty.as_adt(), Some(Adt::Union(_))) {
            return Ok(false);
        }
        return Ok(ty.fields(sema.db).into_iter().any(|(_, field)| {
            let Some(adt) = field.as_adt() else {
                return false;
            };
            builtin_path(sema.db, ModuleDef::Adt(adt)).as_deref()
                == Some("mem::manually_drop::ManuallyDrop")
                && field
                    .type_arguments()
                    .next()
                    .and_then(|ty| ty.as_adt())
                    .is_some_and(|inner| {
                        builtin_path(sema.db, ModuleDef::Adt(inner)).as_deref()
                            == Some("cell::Cell")
                    })
        }));
    }
    if let ast::Expr::PathExpr(path_expression) = &expression {
        let path = path_expression.path().ok_or(Reason::NoNode)?;
        if let Some((PathResolution::Def(ModuleDef::Const(item)), _)) =
            sema.resolve_path_with_subst(&path)
        {
            return active_constant(sema, item, remaining);
        }
        return Ok(false);
    }
    if let ast::Expr::TupleExpr(tuple) = expression {
        return active_fields(sema, tuple.fields(), remaining);
    }
    if let ast::Expr::ArrayExpr(array) = expression {
        return match array.kind() {
            ast::ArrayExprKind::ElementList(fields) => active_fields(sema, fields, remaining),
            ast::ArrayExprKind::Repeat { initializer, .. } => {
                active(sema, initializer.ok_or(Reason::NoNode)?, remaining)
            },
        };
    }
    let ast::Expr::CallExpr(call) = expression else {
        return Ok(false);
    };
    let Some(ast::Expr::PathExpr(callee)) = call.expr() else {
        return Err(Reason::Unresolved);
    };
    let Some(path) = callee.path() else {
        return Err(Reason::Unresolved);
    };
    let resolution = sema.resolve_path(&path).ok_or(Reason::Unresolved)?;
    match resolution {
        PathResolution::Def(ModuleDef::Function(function)) => {
            Ok(is_builtin_cell_new(sema, function))
        },
        PathResolution::Def(ModuleDef::EnumVariant(variant)) => {
            let Some(ty) = sema.type_of_expr(&ast::Expr::CallExpr(call.clone())) else {
                return Err(Reason::Unresolved);
            };
            let Some(Adt::Enum(found)) = ty.original.as_adt() else {
                return Err(Reason::Unresolved);
            };
            if variant.parent_enum(sema.db) != found {
                return Err(Reason::Unresolved);
            }
            active_arguments(sema, call.arg_list(), remaining)
        },
        PathResolution::Def(ModuleDef::Adt(Adt::Struct(struct_))) => {
            let Some(ty) = sema.type_of_expr(&ast::Expr::CallExpr(call.clone())) else {
                return Err(Reason::Unresolved);
            };
            if ty.original.as_adt() != Some(Adt::Struct(struct_))
                || struct_.kind(sema.db) != StructKind::Tuple
            {
                return Err(Reason::Unresolved);
            }
            active_arguments(sema, call.arg_list(), remaining)
        },
        PathResolution::SelfType(implementation) => {
            let Some(ty) = sema.type_of_expr(&ast::Expr::CallExpr(call.clone())) else {
                return Err(Reason::Unresolved);
            };
            let Some(adt) = implementation.self_ty(sema.db).as_adt() else {
                return Err(Reason::Unresolved);
            };
            if ty.original.as_adt() != Some(adt)
                || !matches!(adt, Adt::Struct(item) if item.kind(sema.db) == StructKind::Tuple)
            {
                return Err(Reason::Unresolved);
            }
            active_arguments(sema, call.arg_list(), remaining)
        },
        _ => Ok(false),
    }
}

fn active_constant(sema: &Sema<'_>, item: Const, remaining: &mut u16) -> Result<bool, Reason> {
    let source = sema.source(item).ok_or(Reason::Unresolved)?;
    let expression = source.value.body().ok_or(Reason::Unresolved)?;
    active(sema, expression, remaining)
}

fn active_arguments(
    sema: &Sema<'_>,
    arguments: Option<ast::ArgList>,
    remaining: &mut u16,
) -> Result<bool, Reason> {
    let Some(arguments) = arguments else {
        return Ok(false);
    };
    active_fields(sema, arguments.args(), remaining)
}

fn active_fields(
    sema: &Sema<'_>,
    fields: impl Iterator<Item = ast::Expr>,
    remaining: &mut u16,
) -> Result<bool, Reason> {
    for argument in fields {
        if active(sema, argument, remaining)? {
            return Ok(true);
        }
    }
    Ok(false)
}

fn is_builtin_cell_new(sema: &Sema<'_>, function: Function) -> bool {
    if function.name(sema.db).as_str() != "new" {
        return false;
    }
    let Some(item) = function.as_assoc_item(sema.db) else {
        return false;
    };
    let AssocItemContainer::Impl(implementation) = item.container(sema.db) else {
        return false;
    };
    if implementation.trait_(sema.db).is_some() {
        return false;
    }
    matches!(
        implementation.self_ty(sema.db).as_adt(),
        Some(Adt::Struct(cell))
            if builtin_path(sema.db, ModuleDef::Adt(Adt::Struct(cell))).as_deref()
                == Some("cell::Cell")
    )
}
