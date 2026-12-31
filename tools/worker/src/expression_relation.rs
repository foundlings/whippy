use ra_ap_hir::{Semantics, Type};
use ra_ap_ide_db::RootDatabase;
use ra_ap_syntax::{SourceFile, ast};
use whippy_evidence::{Answer, Reason, Span};

fn original<'db>(
    sema: &Semantics<'db, RootDatabase>,
    source: &SourceFile,
    span: Span,
) -> Result<Type<'db>, Reason> {
    let expression = crate::answer::node::<ast::Expr>(source, span).ok_or(Reason::NoNode)?;
    let ty = sema
        .type_of_expr(&expression)
        .ok_or(Reason::UnknownType)?
        .original;
    if ty.contains_unknown() {
        Err(Reason::UnknownType)
    } else {
        Ok(ty)
    }
}

pub fn same_type(
    sema: &Semantics<'_, RootDatabase>,
    source: &SourceFile,
    left: Span,
    right: Span,
) -> Result<Answer, Reason> {
    Ok(Answer::Holds(
        original(sema, source, left)? == original(sema, source, right)?,
    ))
}

pub fn unadjusted_or_same_payload(
    sema: &Semantics<'_, RootDatabase>,
    source: &SourceFile,
    value: Span,
    container: Span,
) -> Result<Answer, Reason> {
    let expression = crate::answer::node::<ast::Expr>(source, value).ok_or(Reason::NoNode)?;
    let info = sema.type_of_expr(&expression).ok_or(Reason::UnknownType)?;
    if info.original.contains_unknown() {
        return Err(Reason::UnknownType);
    }
    if !info.has_adjustment() {
        return Ok(Answer::Holds(true));
    }
    let value = info.original;
    let container = original(sema, source, container)?;
    let argument = container
        .type_arguments()
        .next()
        .ok_or(Reason::UnknownType)?;
    Ok(Answer::Holds(value == argument))
}

pub fn same_referent(
    sema: &Semantics<'_, RootDatabase>,
    source: &SourceFile,
    left: Span,
    right: Span,
) -> Result<Answer, Reason> {
    let (mut left_type, mut left_depth) = (original(sema, source, left)?, 0_usize);
    let (mut right_type, mut right_depth) = (original(sema, source, right)?, 0_usize);
    while let Some((inner, _)) = left_type.as_reference() {
        left_type = inner;
        left_depth = left_depth.checked_add(1).ok_or(Reason::UnknownType)?;
    }
    while let Some((inner, _)) = right_type.as_reference() {
        right_type = inner;
        right_depth = right_depth.checked_add(1).ok_or(Reason::UnknownType)?;
    }
    Ok(Answer::Holds(
        left_depth >= right_depth && left_type == right_type,
    ))
}

pub fn same_local(
    sema: &Semantics<'_, RootDatabase>,
    source: &SourceFile,
    left: Span,
    right: Span,
) -> Result<Answer, Reason> {
    let left = crate::answer::node::<ast::Expr>(source, left).ok_or(Reason::NoNode)?;
    let right = crate::answer::node::<ast::Expr>(source, right).ok_or(Reason::NoNode)?;
    let left = crate::iterator_maps::local_of(sema, &left)?;
    let right = crate::iterator_maps::local_of(sema, &right)?;
    Ok(Answer::Holds(left.is_some() && left == right))
}
