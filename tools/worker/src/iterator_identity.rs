//! Identity IntoIterator calls whose removal preserves the receiver's use.
use crate::{answer::node, definition::builtin_trait_method};
use ra_ap_hir::{Access, Function, LangItem, ModuleDef, PathResolution, Semantics, Trait, Type};
use ra_ap_ide_db::RootDatabase;
use ra_ap_syntax::{AstNode, SourceFile, ast};
use whippy_evidence::{Answer, Reason, Span};

type Sema<'a> = Semantics<'a, RootDatabase>;

fn into_iter(db: &RootDatabase, function: Function) -> bool {
    function.name(db).as_str() == "into_iter"
        && builtin_trait_method(db, function, "iter::traits::collect::IntoIterator")
}

fn immutable_local(sema: &Sema<'_>, mut expr: ast::Expr) -> Result<bool, Reason> {
    while let ast::Expr::ParenExpr(paren) = expr {
        expr = paren.expr().ok_or(Reason::NoNode)?;
    }
    let ast::Expr::PathExpr(path) = expr else {
        return Ok(false);
    };
    let resolution = sema
        .resolve_path(&path.path().ok_or(Reason::NoNode)?)
        .ok_or(Reason::Unresolved)?;
    Ok(matches!(resolution, PathResolution::Local(local) if !local.is_mut(sema.db)))
}

fn legacy_range(db: &RootDatabase, ty: &Type<'_>) -> bool {
    let Some(adt) = ty.as_adt() else {
        return false;
    };
    let krate = adt.module(db).krate(db);
    krate.is_builtin(db)
        && matches!(
            ModuleDef::Adt(adt)
                .canonical_path(db, krate.edition(db))
                .as_deref(),
            Some("ops::range::Range" | "ops::range::RangeFrom" | "ops::range::RangeInclusive")
        )
}

fn mutable_callback(db: &RootDatabase, function: Function) -> bool {
    if !function
        .self_param(db)
        .is_some_and(|receiver| receiver.access(db) == Access::Exclusive)
    {
        return false;
    }
    let Some(fn_mut) = Trait::lang(db, function.module(db).krate(db), LangItem::FnMut) else {
        return false;
    };
    function
        .params_without_self(db)
        .first()
        .and_then(|parameter| parameter.ty().as_type_param(db))
        .is_some_and(|parameter| parameter.trait_bounds(db).contains(&fn_mut))
}

fn kept_by_method(
    sema: &Sema<'_>,
    call: &ast::MethodCallExpr,
    receiver_type: &Type<'_>,
) -> Result<bool, Reason> {
    let parent = call
        .syntax()
        .ancestors()
        .skip(1)
        .filter_map(ast::Expr::cast)
        .find(|expr| !matches!(expr, ast::Expr::ParenExpr(_)));
    let Some(ast::Expr::MethodCallExpr(parent)) = parent else {
        return Ok(false);
    };
    let function = sema
        .resolve_method_call(&parent)
        .ok_or(Reason::Unresolved)?;
    let feeds_receiver = parent.receiver().is_some_and(|receiver| {
        receiver
            .syntax()
            .text_range()
            .contains_range(call.syntax().text_range())
    });
    // A chain reports its outermost conversion. Legacy range values keep an
    // explicit iterator conversion before a method so the chain survives edition changes.
    Ok(into_iter(sema.db, function)
        || legacy_range(sema.db, receiver_type)
        || (feeds_receiver && mutable_callback(sema.db, function)))
}

pub fn of(sema: &Sema<'_>, source: &SourceFile, span: Span) -> Result<Answer, Reason> {
    let expression = node::<ast::Expr>(source, span).ok_or(Reason::NoNode)?;
    let ast::Expr::MethodCallExpr(call) = &expression else {
        return Err(Reason::NoNode);
    };
    let function = sema.resolve_method_call(call).ok_or(Reason::Unresolved)?;
    if !into_iter(sema.db, function) {
        return Ok(Answer::Holds(false));
    }
    let receiver = call.receiver().ok_or(Reason::NoNode)?;
    let ty = |expr| {
        let info = sema.type_of_expr(expr).ok_or(Reason::UnknownType)?;
        if info.original.contains_unknown() {
            return Err(Reason::UnknownType);
        }
        Ok(info.original)
    };
    let receiver_type = ty(&receiver)?;
    let output_type = ty(&expression)?;
    if receiver_type == output_type
        && !receiver_type.is_copy(sema.db)
        && !immutable_local(sema, receiver.clone())?
        && !kept_by_method(sema, call, &receiver_type)?
    {
        return Ok(Answer::Holds(true));
    }
    let accepts_receiver = crate::iterator_argument::accepts_receiver(
        sema,
        call,
        &receiver,
        &receiver_type,
        &output_type,
    )?;
    Ok(if accepts_receiver {
        Answer::IteratorArgument
    } else {
        Answer::Holds(false)
    })
}
