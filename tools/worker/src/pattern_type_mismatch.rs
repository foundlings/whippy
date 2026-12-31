use ra_ap_hir::Semantics;
use ra_ap_ide_db::RootDatabase;
use ra_ap_syntax::SourceFile;
use whippy_evidence::{Answer, Reason, Span, Want};

pub(crate) fn adjustment(
    _sema: &Semantics<'_, RootDatabase>,
    _source: &SourceFile,
    _span: Span,
    _want: Want,
) -> Result<Answer, Reason> {
    Ok(Answer::Holds(false))
}
