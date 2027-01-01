use ra_ap_syntax::{SourceFile, ast};
use whippy_evidence::{Answer, Reason, Span};

use crate::{answer::node, float_accuracy::Sema};

pub fn check(sema: &Sema<'_>, source: &SourceFile, span: Span) -> Result<Answer, Reason> {
    let tested = node::<ast::Expr>(source, span).ok_or(Reason::NoNode)?;
    let ty = sema
        .type_of_expr(&tested)
        .ok_or(Reason::UnknownType)?
        .original;
    if ty.is_unknown() {
        return Err(Reason::UnknownType);
    }
    Ok(Answer::Holds(ty.is_float()))
}
