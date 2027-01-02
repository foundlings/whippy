//! Evidence for written calls and operators that provably return the never type.
use ra_ap_syntax::{SourceFile, ast};
use whippy_evidence::{Answer, Reason, Span};

pub fn of(
    sema: &crate::extraction::Sema<'_>,
    source: &SourceFile,
    span: Span,
) -> Result<Answer, Reason> {
    let expression = crate::answer::node::<ast::Expr>(source, span).ok_or(Reason::NoNode)?;
    match &expression {
        ast::Expr::CallExpr(call) => {
            let callee = call.expr().ok_or(Reason::NoNode)?;
            if !sema
                .type_of_expr(&callee)
                .ok_or(Reason::UnknownType)?
                .original
                .is_fn()
            {
                return Ok(Answer::Holds(false));
            }
        },
        ast::Expr::MethodCallExpr(_) | ast::Expr::PrefixExpr(_) | ast::Expr::BinExpr(_) => {},
        _ => return Err(Reason::NoNode),
    }
    // The instantiated result resolves associated outputs such as Add::Output.
    // Use the original type before never-to-any coercion.
    let ty = sema
        .type_of_expr(&expression)
        .ok_or(Reason::UnknownType)?
        .original;
    if ty.contains_unknown() {
        return Err(Reason::UnknownType);
    }
    Ok(Answer::Holds(ty.is_never()))
}
