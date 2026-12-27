//! The bytes each variant of an enum holds, summed over its fields.
use ra_ap_hir::{GenericParam, LayoutError, Semantics, Type};
use ra_ap_ide_db::RootDatabase;
use ra_ap_syntax::ast;
use whippy_evidence::{Answer, Reason, Span};
use crate::answer::node;

/// Keep the layout including padding whenever it is available. Only split
/// tuples whose layout depends on a generic parameter. A type alias can
/// expand to a large tree, so limit the total work per field.
fn add_field<'db>(db: &'db RootDatabase, field: Type<'db>, total: &mut u64) -> Result<(), Reason> {
    let mut pending = Vec::new();
    let mut current = Some(field);
    let mut remaining = 256_usize;
    while let Some(ty) = current.take().or_else(|| pending.pop()) {
        remaining = remaining.checked_sub(1).ok_or(Reason::UnknownLayout)?;
        if ty.as_type_param(db).is_some() {
            continue;
        }
        match ty.layout(db) {
            Ok(layout) => *total = total.saturating_add(layout.size()),
            Err(error @ (LayoutError::HasPlaceholder | LayoutError::HasErrorConst)) => {
                let parameters = ty.generic_params(db);
                if ty.contains_unknown()
                    || parameters.is_empty()
                    || (matches!(error, LayoutError::HasErrorConst)
                        && !parameters
                            .iter()
                            .any(|param| matches!(param, GenericParam::ConstParam(_))))
                {
                    return Err(Reason::UnknownLayout);
                }
                if ty.is_tuple() {
                    let parts = ty.tuple_fields(db);
                    if parts.len().saturating_add(pending.len()) > remaining {
                        return Err(Reason::UnknownLayout);
                    }
                    pending.extend(parts);
                }
            },
            Err(_) => return Err(Reason::UnknownLayout),
        }
    }
    Ok(())
}

/// Largest first, counting only known contributions for generic payloads.
pub fn sizes(
    sema: &Semantics<'_, RootDatabase>,
    source: &ast::SourceFile,
    span: Span,
) -> Result<Answer, Reason> {
    let written = node::<ast::Enum>(source, span).ok_or(Reason::NoNode)?;
    let definition = sema.to_def(&written).ok_or(Reason::Unresolved)?;
    let db = sema.db;
    let mut sizes = Vec::new();
    for variant in definition.variants(db) {
        let mut total = 0_u64;
        for field in variant.fields(db) {
            add_field(db, field.ty(db), &mut total)?;
        }
        sizes.push(total);
    }
    sizes.sort_unstable_by(|a, b| b.cmp(a));
    Ok(Answer::Sizes(sizes))
}
