//! Compare concrete declared call outputs with written local annotations.
use ra_ap_hir::{GenericDef, Semantics};
use ra_ap_syntax::{AstNode, SourceFile, ast};
use ra_ap_ide_db::RootDatabase;
use whippy_evidence::{Answer, Reason, Span};

pub(super) fn of(
    sema: &Semantics<'_, RootDatabase>,
    source: &SourceFile,
    span: Span,
) -> Result<Answer, Reason> {
    let local = super::answer::node::<ast::LetStmt>(source, span).ok_or(Reason::NoNode)?;
    let annotation = local.ty().ok_or(Reason::NoNode)?;
    let initializer = local.initializer().ok_or(Reason::NoNode)?;
    let written = sema.resolve_type(&annotation).ok_or(Reason::UnknownType)?;
    let output = match &initializer {
        ast::Expr::MethodCallExpr(call) => {
            let function = sema.resolve_method_call(call).ok_or(Reason::Unresolved)?;
            let generic = GenericDef::Function(function);
            if !generic.type_params(sema.db).is_empty() || !generic.const_params(sema.db).is_empty() {
                return Ok(Answer::Holds(false));
            }
            function.ret_type(sema.db)
        },
        ast::Expr::CallExpr(call) => {
            let callee = call.expr().ok_or(Reason::NoNode)?;
            let callable = sema.resolve_expr_as_callable(&callee).ok_or(Reason::Unresolved)?;
            let Some(function) = callable.as_function() else {
                return Ok(Answer::Holds(false));
            };
            let generic = GenericDef::Function(function);
            if !generic.type_params(sema.db).is_empty() || !generic.const_params(sema.db).is_empty() {
                return Ok(Answer::Holds(false));
            }
            function.ret_type(sema.db)
        },
        _ => return Ok(Answer::Holds(false)),
    };
    Ok(Answer::Holds(!output.contains_unknown() && written == output))
}
