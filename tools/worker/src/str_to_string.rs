//! Resolve string slice receivers and conversion function items.
use ra_ap_hir::CallableKind;
use ra_ap_syntax::{AstNode, SourceFile, ast, ast::HasArgList};
use whippy_evidence::{Answer, Reason, Span};

use crate::{answer::node, extraction::Sema};

pub fn of(sema: &Sema<'_>, source: &SourceFile, span: Span) -> Result<Answer, Reason> {
    let expression = node::<ast::Expr>(source, span).ok_or(Reason::NoNode)?;
    if let ast::Expr::MethodCallExpr(call) = &expression {
        if call.name_ref().is_none_or(|name| name.text() != "to_string")
            || call.arg_list().is_none_or(|args| args.args().next().is_some())
        {
            return Ok(Answer::Holds(false));
        }
        let function = sema.resolve_method_call(call).ok_or(Reason::Unresolved)?;
        let standard = crate::definition::builtin_trait_method(
            sema.db,
            function,
            "string::ToString",
        );
        let receiver = call.receiver().ok_or(Reason::NoNode)?;
        let ty = sema.type_of_expr(&receiver).ok_or(Reason::UnknownType)?.original;
        return Ok(Answer::Holds(standard && ty.is_reference() && !ty.strip_references().is_reference() && ty.strip_references().is_str()));
    }
    let ast::Expr::PathExpr(path) = expression else {
        return Ok(Answer::Holds(false));
    };
    let parent = path.syntax().parent().ok_or(Reason::NoNode)?;
    let call = parent.ancestors().find_map(ast::CallExpr::cast).ok_or(Reason::NoNode)?;
    let args = call.arg_list().ok_or(Reason::NoNode)?;
    if !args.args().any(|arg| arg.syntax() == path.syntax()) {
        return Ok(Answer::Holds(false));
    }
    let callable = sema.resolve_expr_as_callable(&ast::Expr::PathExpr(path))
        .ok_or(Reason::Unresolved)?;
    let CallableKind::Function(function) = callable.kind() else {
        return Ok(Answer::Holds(false));
    };
    let Some(parameter) = callable.params(sema.db).first().map(|parameter| parameter.ty()) else {
        return Ok(Answer::Holds(false));
    };
    let input_is_str_ref = parameter.is_reference()
        && !parameter.strip_references().is_reference()
        && parameter.strip_references().is_str();
    let standard = function.name(sema.db) == "to_string"
        && crate::definition::builtin_trait_method(sema.db, function, "string::ToString");
    Ok(Answer::Holds(standard && input_is_str_ref))
}
