//! Resolve string slice receivers and conversion function items.

use ra_ap_syntax::{SourceFile, ast, ast::HasArgList};
use whippy_evidence::{Answer, Reason, Span};

use crate::{answer::node, extraction::Sema};

pub fn of(sema: &Sema<'_>, source: &SourceFile, span: Span) -> Result<Answer, Reason> {
    let expression = node::<ast::Expr>(source, span).ok_or(Reason::NoNode)?;
    if let ast::Expr::MethodCallExpr(call) = &expression {
        if call
            .name_ref()
            .is_none_or(|name| name.text() != "to_string")
            || call
                .arg_list()
                .is_none_or(|args| args.args().next().is_some())
        {
            return Ok(Answer::Holds(false));
        }
        let function = sema.resolve_method_call(call).ok_or(Reason::Unresolved)?;
        let standard =
            crate::definition::builtin_trait_method(sema.db, function, "string::ToString");
        let receiver = call.receiver().ok_or(Reason::NoNode)?;
        let ty = sema
            .type_of_expr(&receiver)
            .ok_or(Reason::UnknownType)?
            .original;
        return Ok(Answer::Holds(
            standard && ty.as_reference().is_some_and(|(t, _)| t.is_str()),
        ));
    }
    let callable = sema
        .resolve_expr_as_callable(&expression)
        .ok_or(Reason::Unresolved)?;
    let Some(function) = callable.as_function() else {
        return Ok(Answer::Holds(false));
    };
    let standard = function.name(sema.db).as_str() == "to_string"
        && crate::definition::builtin_trait_method(sema.db, function, "string::ToString");
    let params = callable.params(sema.db);
    let input_is_str_ref = params
        .first()
        .and_then(|p| p.ty().as_reference())
        .is_some_and(|(t, _)| t.is_str());
    Ok(Answer::Holds(standard && input_is_str_ref))
}
