//! The bytes each variant of an enum holds, summed over its fields.
use ra_ap_hir::Semantics;
use ra_ap_ide_db::RootDatabase;
use ra_ap_syntax::{ast, ast::HasGenericParams};
use whippy_evidence::{Answer, Reason, Span};
use crate::answer::node;

/// Largest first. In a generic enum a field of unknown size counts nothing, as
/// for Clippy. Anywhere else an unknown size is a failure to measure, and a
/// comparison with it would be a guess.
pub fn sizes(
    sema: &Semantics<'_, RootDatabase>,
    source: &ast::SourceFile,
    span: Span,
) -> Result<Answer, Reason> {
    let written = node::<ast::Enum>(source, span).ok_or(Reason::NoNode)?;
    let generic = written.generic_param_list().is_some();
    let definition = sema.to_def(&written).ok_or(Reason::Unresolved)?;
    let db = sema.db;
    let mut sizes = Vec::new();
    for variant in definition.variants(db) {
        let mut total = 0_u64;
        for field in variant.fields(db) {
            match field.ty(db).layout(db) {
                Ok(layout) => total = total.saturating_add(layout.size()),
                Err(_) if generic => {},
                Err(_unmeasured) => return Err(Reason::UnknownLayout),
            }
        }
        sizes.push(total);
    }
    sizes.sort_unstable_by(|a, b| b.cmp(a));
    Ok(Answer::Sizes(sizes))
}
