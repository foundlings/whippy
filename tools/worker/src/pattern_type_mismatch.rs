use ra_ap_hir::Semantics;
use ra_ap_ide_db::RootDatabase;
use ra_ap_syntax::{SourceFile, ast};
use whippy_evidence::{Answer, Reason, Span};

pub(crate) fn adjustment(
    sema: &Semantics<'_, RootDatabase>,
    source: &SourceFile,
    span: Span,
) -> Result<Answer, Reason> {
    let pattern = crate::answer::node::<ast::Pat>(source, span).ok_or(Reason::NoNode)?;
    let ty = sema
        .type_of_pat(&pattern)
        .ok_or(Reason::UnknownType)?
        .original;
    if ty.contains_unknown() {
        return Err(Reason::UnknownType);
    }
    let adjustments = sema.pattern_adjustments(&pattern);
    let Some(adjustment) = adjustments.first() else {
        return Ok(Answer::Holds(false));
    };
    Ok(Answer::Holds(adjustment.is_reference()))
}
