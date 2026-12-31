//! Evidence for written calls that provably return the never type.
use ra_ap_syntax::{SourceFile, ast};
use whippy_evidence::{Answer, Reason, Span};

pub fn of(
    sema: &crate::extraction::Sema<'_>,
    source: &SourceFile,
    span: Span,
) -> Result<Answer, Reason> {
    let expression = crate::answer::node::<ast::Expr>(source, span).ok_or(Reason::NoNode)?;
    let diverges = match &expression {
        ast::Expr::CallExpr(call) => {
            let callee = call.expr().ok_or(Reason::NoNode)?;
            let callee_type = sema
                .type_of_expr(&callee)
                .ok_or(Reason::UnknownType)?
                .original;
            callee_type.is_fn()
                && callee_type
                    .as_callable(sema.db)
                    .ok_or(Reason::UnknownType)?
                    .return_type(sema.db)
                    .is_never()
        },
        ast::Expr::MethodCallExpr(_) => sema
            .type_of_expr(&expression)
            .ok_or(Reason::UnknownType)?
            .original
            .is_never(),
        _ => return Err(Reason::NoNode),
    };
    Ok(Answer::Holds(diverges))
}
