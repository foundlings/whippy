use crate::{answer::node, extraction::Sema};
use ra_ap_syntax::{AstNode, SourceFile, ast};
use whippy_evidence::{Answer, Reason, Span};

pub fn of(sema: &Sema<'_>, source: &SourceFile, span: Span) -> Result<Answer, Reason> {
    let condition = node::<ast::BinExpr>(source, span).ok_or(Reason::NoNode)?;
    let left = condition.lhs().ok_or(Reason::NoNode)?;
    let right = condition.rhs().ok_or(Reason::NoNode)?;
    for operand in [&left, &right] {
        let ty = sema
            .type_of_expr(operand)
            .ok_or(Reason::UnknownType)?
            .original;
        if ty.is_unknown() {
            return Err(Reason::UnknownType);
        }
        if !ty.is_float() {
            return Ok(Answer::Holds(false));
        }
    }
    Ok(Answer::Holds(true))
}
