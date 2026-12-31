use ra_ap_hir::Semantics;
use ra_ap_ide_db::RootDatabase;
use ra_ap_syntax::{SourceFile, ast};
use whippy_evidence::{Answer, PatternReference, Reason, Span};

pub(crate) fn adjustment(
    sema: &Semantics<'_, RootDatabase>,
    source: &SourceFile,
    span: Span,
    wanted: PatternReference,
) -> Result<Answer, Reason> {
    let pattern = crate::answer::node::<ast::Pat>(source, span).ok_or(Reason::NoNode)?;
    let ty = sema.type_of_pat(&pattern).ok_or(Reason::UnknownType)?.original;
    if ty.contains_unknown() {
        return Err(Reason::UnknownType);
    }
    let Some(adjustment) = sema.pattern_adjustments(&pattern).first() else {
        return Ok(Answer::Holds(false));
    };
    let matches = if !adjustment.is_reference() {
        false
    } else {
        match wanted {
            PatternReference::Shared => !adjustment.is_mutable_reference(),
            PatternReference::Mutable => adjustment.is_mutable_reference(),
        }
    };
    Ok(Answer::Holds(matches))
}
