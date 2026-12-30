use ra_ap_syntax::{
    AstNode, SourceFile,
    ast::{self, ArithOp, BinaryOp},
};
use whippy_evidence::{Answer, Reason, Span};

use crate::{
    float_accuracy::Sema,
    float_hypot::{enclosing_hypotenuse, square_power},
};

pub fn check(sema: &Sema<'_>, source: &SourceFile, span: Span) -> Result<Answer, Reason> {
    let call = crate::answer::node::<ast::MethodCallExpr>(source, span).ok_or(Reason::NoNode)?;
    let parent = call
        .syntax()
        .ancestors()
        .skip(1)
        .find(|ancestor| !ast::ParenExpr::can_cast(ancestor.kind()))
        .and_then(ast::BinExpr::cast)
        .ok_or(Reason::NoNode)?;
    let is_addend = matches!(
        parent.op_kind(),
        Some(BinaryOp::ArithOp(ArithOp::Add | ArithOp::Sub))
    );
    Ok(Answer::Holds(
        is_addend && square_power(sema, &call)? && !enclosing_hypotenuse(sema, parent.syntax())?,
    ))
}
