//! Prove a lower bound for written generic result error layouts.
use ra_ap_hir::{Adt, Semantics, Type};
use ra_ap_ide_db::RootDatabase;
use ra_ap_syntax::{SourceFile, ast};
use whippy_evidence::{Answer, Reason, Span};

use crate::answer::node;

const MAX_DEPTH: u8 = 24;
const MAX_WORK: usize = 512;

pub fn of(
    sema: &Semantics<'_, RootDatabase>,
    source: &SourceFile,
    span: Span,
) -> Result<Answer, Reason> {
    let written = node::<ast::Type>(source, span).ok_or(Reason::NoNode)?;
    let ty = sema.resolve_type(&written).ok_or(Reason::UnknownType)?;
    if ty.is_unknown() || ty.contains_unknown() {
        return Err(Reason::UnknownType);
    }
    let mut remaining = MAX_WORK;
    Ok(Answer::Holds(
        lower_bound(sema.db, &ty, MAX_DEPTH, &mut remaining)? >= 128,
    ))
}

fn lower_bound<'db>(
    db: &'db RootDatabase,
    ty: &Type<'db>,
    depth: u8,
    remaining: &mut usize,
) -> Result<u64, Reason> {
    *remaining = remaining.checked_sub(1).ok_or(Reason::UnknownLayout)?;
    if ty.as_type_param(db).is_some() {
        return Ok(0);
    }
    if let Ok(layout) = ty.layout(db) {
        return Ok(layout.size());
    }
    let next_depth = depth.checked_sub(1).ok_or(Reason::UnknownLayout)?;
    if ty.is_tuple() {
        let fields = ty.tuple_fields(db);
        let mut total = 0_u64;
        for field in fields {
            total = total.saturating_add(lower_bound(db, &field, next_depth, remaining)?);
        }
        return Ok(total);
    }
    if ty.is_array() {
        let (element, count) = ty.as_array(db).ok_or(Reason::UnknownLayout)?;
        let element_size = lower_bound(db, &element, next_depth, remaining)?;
        return Ok(
            element_size.saturating_mul(u64::try_from(count).map_err(|_| Reason::UnknownLayout)?)
        );
    }
    match ty.as_adt() {
        Some(Adt::Struct(_)) => {
            let mut total = 0_u64;
            for (_, field) in ty.fields(db) {
                total = total.saturating_add(lower_bound(db, &field, next_depth, remaining)?);
            }
            Ok(total)
        },
        Some(Adt::Union(_)) => {
            let mut largest = 0_u64;
            for (_, field) in ty.fields(db) {
                largest = largest.max(lower_bound(db, &field, next_depth, remaining)?);
            }
            Ok(largest)
        },
        _ => Err(Reason::UnknownLayout),
    }
}
