//! Evidence specific to replacing a length comparison with is_empty.
use crate::{answer::node, collection_use::standard, extraction::Sema};
use ra_ap_hir::{AssocItem, Impl, MacroKind};
use ra_ap_syntax::{AstNode, SourceFile, ast};
use whippy_evidence::{Reason, Span};

pub fn available(
    sema: &Sema<'_>,
    source: &SourceFile,
    span: Span,
    ranges: bool,
) -> Result<bool, Reason> {
    let call = node::<ast::MethodCallExpr>(source, span).ok_or(Reason::NoNode)?;
    let receiver = call.receiver().ok_or(Reason::NoNode)?;
    let ty = sema
        .type_of_expr(&receiver)
        .ok_or(Reason::UnknownType)?
        .original
        .strip_references();
    if ty.contains_unknown() {
        return Err(Reason::UnknownType);
    }
    let db = sema.db;
    let usable = |item: AssocItem| {
        matches!(item, AssocItem::Function(f) if f.name(db).as_str()=="is_empty"
        && f.has_self_param(db) && f.params_without_self(db).is_empty() && !f.is_unstable(db))
    };
    let mut seen = Vec::new();
    for step in ty.autoderef(db).take(128) {
        if seen.contains(&step) {
            return Ok(false);
        }
        if step.is_array() || step.is_slice() || step.is_str() {
            return Ok(true);
        }
        if let Some(principal) = step.as_dyn_trait() {
            return Ok(principal.items(db).into_iter().any(usable));
        }
        if step.as_adt().is_none() {
            return Ok(false);
        }
        if standard(
            sema,
            &step,
            &["ops::range::Range", "ops::range::RangeInclusive"],
        ) {
            return Ok(ranges);
        }
        if Impl::all_for_type(db, step.clone())
            .into_iter()
            .filter(|imp| imp.trait_(db).is_none())
            .any(|imp| imp.items(db).into_iter().any(usable))
        {
            return Ok(true);
        }
        seen.push(step);
    }
    Ok(false)
}

pub fn literal(
    sema: &Sema<'_>,
    source: &SourceFile,
    span: Span,
    bound: u128,
) -> Result<bool, Reason> {
    let call = node::<ast::MacroCall>(source, span).ok_or(Reason::NoNode)?;
    let item = sema.resolve_macro_call(&call).ok_or(Reason::Unresolved)?;
    if item.kind(sema.db) != MacroKind::Declarative
        || item.module(sema.db).krate(sema.db)
            != sema.scope(call.syntax()).ok_or(Reason::Unresolved)?.krate()
    {
        return Ok(false);
    }
    let expansion = sema.expand_macro_call(&call).ok_or(Reason::Unresolved)?;
    let Some(mut expr) = ast::Expr::cast(expansion.value) else {
        return Ok(false);
    };
    while let ast::Expr::ParenExpr(inner) = expr {
        expr = inner.expr().ok_or(Reason::NoNode)?
    }
    let ast::Expr::Literal(value) = expr else {
        return Ok(false);
    };
    let ast::LiteralKind::IntNumber(number) = value.kind() else {
        return Ok(false);
    };
    Ok(number.value().map_err(|_parse| Reason::NoNode)? == bound)
}
