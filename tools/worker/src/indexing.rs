use ra_ap_hir::{Adt, ModuleDef, PathResolution, Semantics, Type};
use ra_ap_ide_db::RootDatabase;
use ra_ap_syntax::{
    SourceFile,
    ast::{self, Expr, RangeItem, RangeOp},
};
use whippy_evidence::{
    Answer, Constant, IndexArgument, IndexedCollection, Indexing, RangeEnd, Reason, Span,
};

fn collection(db: &RootDatabase, ty: &Type<'_>) -> Option<IndexedCollection> {
    let ty = ty.strip_references();
    if ty.is_array() {
        return Some(IndexedCollection::Array {
            length: ty.as_array(db).map(|(_, length)| length),
        });
    }
    if ty.as_slice().is_some() {
        return Some(IndexedCollection::SliceOrVec);
    }
    let adt @ Adt::Struct(_) = ty.as_adt()? else {
        return None;
    };
    let krate = adt.module(db).krate(db);
    (krate.is_builtin(db)
        && ModuleDef::Adt(adt)
            .canonical_path(db, krate.edition(db))
            .as_deref()
            == Some("vec::Vec"))
    .then_some(IndexedCollection::SliceOrVec)
}

fn unparenthesized(mut expr: Expr) -> Result<Expr, Reason> {
    while let Expr::ParenExpr(paren) = expr {
        expr = paren.expr().ok_or(Reason::NoNode)?;
    }
    Ok(expr)
}

fn bound(sema: &Semantics<'_, RootDatabase>, expr: Expr) -> Result<Constant, Reason> {
    let expr = unparenthesized(expr)?;
    // Inline consts are evaluated even if their body calls a function. Without a
    // numeric value we cannot decide whether a range bound is out of bounds.
    if matches!(&expr, Expr::BlockExpr(block) if block.const_token().is_some()) {
        return Ok(Constant::Unknown);
    }
    // A written cast is outside Clippy's local constant evaluator.
    if matches!(expr, Expr::CastExpr(_)) {
        return Ok(Constant::Runtime);
    }
    let value = crate::constant::direct(sema, &expr)?;
    if value == Constant::Runtime
        && let Expr::PathExpr(path) = expr
        && let Some(path) = path.path()
        && matches!(
            sema.resolve_path(&path),
            Some(PathResolution::Def(ModuleDef::Const(_)))
        )
    {
        return Ok(Constant::Unknown);
    }
    Ok(value)
}

fn argument(sema: &Semantics<'_, RootDatabase>, index: Expr) -> Result<IndexArgument, Reason> {
    let index = unparenthesized(index)?;
    let Expr::RangeExpr(range) = index else {
        return bound(sema, index).map(IndexArgument::Element);
    };
    let start = range.start().map(|start| bound(sema, start)).transpose()?;
    let end = match (range.op_kind(), range.end()) {
        (Some(RangeOp::Exclusive), None) => RangeEnd::Unbounded,
        (Some(RangeOp::Exclusive), Some(end)) => RangeEnd::Exclusive(bound(sema, end)?),
        (Some(RangeOp::Inclusive), Some(end)) => RangeEnd::Inclusive(bound(sema, end)?),
        (None | Some(RangeOp::Inclusive), None) | (None, Some(_)) => return Err(Reason::NoNode),
    };
    Ok(IndexArgument::Range { start, end })
}

pub fn of(
    sema: &Semantics<'_, RootDatabase>,
    source: &SourceFile,
    span: Span,
) -> Result<Answer, Reason> {
    let index = crate::answer::node::<ast::IndexExpr>(source, span).ok_or(Reason::NoNode)?;
    let base = index.base().ok_or(Reason::NoNode)?;
    let ty = sema
        .type_of_expr(&base)
        .ok_or(Reason::UnknownType)?
        .original;
    if ty.is_unknown() {
        return Err(Reason::UnknownType);
    }
    let Some(collection) = collection(sema.db, &ty) else {
        return Ok(Answer::Indexing(None));
    };
    let result = sema
        .type_of_expr(&index.clone().into())
        .ok_or(Reason::UnknownType)?
        .original;
    if result.is_unknown() {
        return Err(Reason::UnknownType);
    }
    let argument = argument(sema, index.index().ok_or(Reason::NoNode)?)?;
    Ok(Answer::Indexing(Some(Indexing {
        collection,
        argument,
    })))
}
