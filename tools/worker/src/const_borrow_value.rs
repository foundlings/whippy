//! Prove interior mutability in the observed part of an initialized constant product.
use ra_ap_hir::{Adt, Const, ModuleDef, PathResolution, StructKind, Type};
use ra_ap_syntax::ast::{self, HasArgList};

use crate::{definition::builtin_path, extraction::Sema};

pub(crate) enum Projection {
    Field(usize),
    Index(usize),
    AnyIndex,
    Unsupported,
}

pub(crate) fn definitely_mutable(sema: &Sema<'_>, ty: &Type<'_>, remaining: &mut u16) -> bool {
    let Some(next) = remaining.checked_sub(1) else {
        return false;
    };
    *remaining = next;
    if let Some((element, _)) = ty.as_array(sema.db) {
        return definitely_mutable(sema, &element, remaining);
    }
    if ty.is_tuple() {
        return ty
            .tuple_fields(sema.db)
            .iter()
            .any(|field| definitely_mutable(sema, field, remaining));
    }
    let Some(adt @ Adt::Struct(_)) = ty.as_adt() else {
        return false;
    };
    matches!(
        builtin_path(sema.db, ModuleDef::Adt(adt)).as_deref(),
        Some("cell::Cell" | "cell::UnsafeCell")
    ) || ty
        .fields(sema.db)
        .iter()
        .any(|(_, field)| definitely_mutable(sema, field, remaining))
}

pub(crate) fn product_value(sema: &Sema<'_>, item: Const, projections: &[Projection]) -> bool {
    let Some(value) = sema.source(item).and_then(|source| source.value.body()) else {
        return false;
    };
    let Some(ty) = sema.type_of_expr(&value).map(|info| info.original) else {
        return false;
    };
    (ty.is_tuple() || ty.as_array(sema.db).is_some() || matches!(ty.as_adt(), Some(Adt::Struct(_))))
        && active_value(sema, value, projections, &mut 64)
}

fn active_value(
    sema: &Sema<'_>,
    value: ast::Expr,
    projections: &[Projection],
    remaining: &mut u16,
) -> bool {
    let Some(next) = remaining.checked_sub(1) else {
        return false;
    };
    *remaining = next;
    if let ast::Expr::ParenExpr(paren) = value {
        return paren
            .expr()
            .is_some_and(|value| active_value(sema, value, projections, remaining));
    }
    let Some(ty) = sema.type_of_expr(&value).map(|info| info.original) else {
        return false;
    };
    if projections.is_empty() && definitely_mutable(sema, &ty, remaining) {
        return true;
    }
    match value {
        ast::Expr::ArrayExpr(array) if ty.as_array(sema.db).is_some() => {
            let ast::ArrayExprKind::ElementList(elements) = array.kind() else {
                return false;
            };
            match projections.split_last() {
                Some((Projection::Index(index), rest)) => elements
                    .into_iter()
                    .nth(*index)
                    .is_some_and(|value| active_value(sema, value, rest, remaining)),
                Some((Projection::AnyIndex, rest)) => elements
                    .into_iter()
                    .any(|value| active_value(sema, value, rest, remaining)),
                None => elements
                    .into_iter()
                    .any(|value| active_value(sema, value, &[], remaining)),
                _ => false,
            }
        },
        ast::Expr::TupleExpr(tuple) if ty.is_tuple() => {
            tuple_values(sema, tuple.fields(), projections, remaining)
        },
        ast::Expr::CallExpr(call) => constructor(sema, &call, &ty, projections, remaining),
        _ => false,
    }
}

fn tuple_values(
    sema: &Sema<'_>,
    mut values: impl Iterator<Item = ast::Expr>,
    projections: &[Projection],
    remaining: &mut u16,
) -> bool {
    match projections.split_last() {
        Some((Projection::Field(index), rest)) => values
            .nth(*index)
            .is_some_and(|value| active_value(sema, value, rest, remaining)),
        None => values.any(|value| active_value(sema, value, &[], remaining)),
        _ => false,
    }
}

fn constructor(
    sema: &Sema<'_>,
    call: &ast::CallExpr,
    ty: &Type<'_>,
    projections: &[Projection],
    remaining: &mut u16,
) -> bool {
    let Some(ast::Expr::PathExpr(callee)) = call.expr() else {
        return false;
    };
    let (Some(adt), Some(path), Some(args)) = (ty.as_adt(), callee.path(), call.arg_list()) else {
        return false;
    };
    match sema.resolve_path(&path) {
        Some(PathResolution::Def(ModuleDef::Adt(Adt::Struct(item))))
            if Adt::Struct(item) == adt && item.kind(sema.db) == StructKind::Tuple =>
        {
            tuple_values(sema, args.args(), projections, remaining)
        },
        Some(PathResolution::SelfType(implementation))
            if implementation.self_ty(sema.db).as_adt() == Some(adt)
                && matches!(adt, Adt::Struct(item) if item.kind(sema.db) == StructKind::Tuple) =>
        {
            tuple_values(sema, args.args(), projections, remaining)
        },
        Some(PathResolution::Def(ModuleDef::EnumVariant(variant)))
            if projections.is_empty()
                && variant.name(sema.db).as_str() == "Some"
                && Adt::Enum(variant.parent_enum(sema.db)) == adt
                && builtin_path(sema.db, ModuleDef::Adt(adt)).as_deref()
                    == Some("option::Option") =>
        {
            args.args()
                .next()
                .is_some_and(|value| active_value(sema, value, &[], remaining))
        },
        _ => false,
    }
}
