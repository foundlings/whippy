use ra_ap_hir::{Semantics};
use ra_ap_ide_db::RootDatabase;
use ra_ap_syntax::{SourceFile, ast};
use whippy_evidence::{Answer, Reason, Span};

/// Return the known byte size for a written parameter type that implements Copy.
pub fn of(
    sema: &Semantics<'_, RootDatabase>,
    source: &SourceFile,
    span: Span,
) -> Result<Answer, Reason> {
    let written = crate::answer::node::<ast::Type>(source, span).ok_or(Reason::NoNode)?;
    let ty = sema.resolve_type(&written).ok_or(Reason::UnknownType)?;
    if ty.is_unknown() || ty.contains_unknown() {
        return Err(Reason::UnknownType);
    }
    if ty.is_reference() || !ty.is_copy(sema.db) {
        return Ok(Answer::Sizes(Vec::new()));
    }
    let layout = ty.layout(sema.db).map_err(|_| Reason::Unresolved)?;
    Ok(Answer::Sizes(vec![layout.size()]))
}
