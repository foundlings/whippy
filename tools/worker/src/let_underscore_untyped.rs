use ra_ap_syntax::{SourceFile, ast};
use whippy_evidence::{Answer, Reason, Span};

use crate::extraction::Sema;

pub fn of(sema: &Sema<'_>, source: &SourceFile, span: Span) -> Result<Answer, Reason> {
    let value = crate::answer::node::<ast::Expr>(source, span).ok_or(Reason::NoNode)?;
    let ty = sema.type_of_expr(&value).ok_or(Reason::UnknownType)?.original;
    if ty.contains_unknown() || ty.is_closure() || value.syntax().text().to_string().contains("||") {
        return Err(Reason::UnknownType);
    }
    Ok(Answer::Holds(true))
}
