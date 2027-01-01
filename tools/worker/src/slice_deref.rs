//! Distinguish full-range projection through Vec or String from reborrowing a slice.
use ra_ap_syntax::{SourceFile, ast};
use whippy_evidence::{Answer, Reason, Span, SliceDeref};
use crate::extraction::Sema;

pub fn of(sema: &Sema<'_>, source: &SourceFile, span: Span) -> Result<Answer, Reason> {
    let borrow = crate::answer::node::<ast::RefExpr>(source, span).ok_or(Reason::NoNode)?;
    let Some(ast::Expr::IndexExpr(index)) = borrow.expr() else {
        return Err(Reason::NoNode);
    };
    let mut ty = sema
        .type_of_expr(&index.base().ok_or(Reason::NoNode)?)
        .ok_or(Reason::UnknownType)?
        .original;
    let mutable = ty.is_mutable_reference();
    let mut depth = 0u8;
    while let Some((inner, _)) = ty.as_reference() {
        depth = depth.checked_add(1).ok_or(Reason::UnknownType)?;
        ty = inner;
    }
    if ty.is_unknown() {
        return Err(Reason::UnknownType);
    }
    let evidence = if crate::collection_use::standard(sema, &ty, &["vec::Vec", "string::String"]) {
        Some(SliceDeref::Container { depth })
    } else if depth > 0 && (ty.as_slice().is_some() || ty.is_str()) {
        let info = sema
            .type_of_expr(&ast::Expr::RefExpr(borrow))
            .ok_or(Reason::UnknownType)?;
        if mutable || info.adjusted().is_mutable_reference() {
            Some(SliceDeref::Reborrow { depth })
        } else {
            Some(SliceDeref::Shared { depth })
        }
    } else {
        None
    };
    Ok(Answer::SliceDeref(evidence))
}
