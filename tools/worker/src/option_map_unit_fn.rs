use crate::iterator_maps::{Container, Sema, argument, method_owner, function_of, resolved_type};
use ra_ap_syntax::{SourceFile, ast};
use whippy_evidence::{Answer, Reason, Span, Type};

pub(crate) fn of(sema: &Sema<'_>, source: &SourceFile, span: Span) -> Result<Answer, Reason> {
    let call = crate::answer::node::<ast::MethodCallExpr>(source, span).ok_or(Reason::NoNode)?;
    if !matches!(
        method_owner(sema, &call)?,
        Some(Container::Option | Container::Result)
    ) {
        return Ok(Answer::Holds(false));
    }
    let callback = argument(&call)?;
    if let ast::Expr::ClosureExpr(closure) = callback {
        let ty = resolved_type(sema, &closure.body().ok_or(Reason::NoNode)?)?;
        return Ok(if ty.is_never() {
            Answer::Type(Type::Never)
        } else {
            Answer::Holds(ty.is_unit())
        });
    }
    if function_of(sema, &callback)?.is_none() {
        return Ok(Answer::Holds(false));
    }
    let output = sema
        .resolve_expr_as_callable(&callback)
        .ok_or(Reason::UnknownType)?
        .return_type(sema.db);
    if output.contains_unknown() {
        return Err(Reason::UnknownType);
    }
    Ok(Answer::Holds(output.is_unit() || output.is_never()))
}
