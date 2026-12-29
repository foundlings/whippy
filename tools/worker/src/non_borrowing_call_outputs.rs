//! Verify that relocating a written initializer won't extend a call's borrow.
use ra_ap_hir::{GenericDef, Semantics, Type};
use ra_ap_ide_db::RootDatabase;
use ra_ap_syntax::{AstNode, SourceFile, ast};
use whippy_evidence::{Answer, Reason, Span};

fn without_regions<'db>(db: &'db RootDatabase, output: &Type<'db>) -> bool {
    let mut proven = true;
    output.walk(db, |part| {
        // The public HIR type view erases late-bound regions. Reject references
        // and ADTs that can carry regions even when their arguments are erased.
        let region_free_adt = part
            .as_adt()
            .is_some_and(|adt| GenericDef::Adt(adt).lifetime_params(db).is_empty());
        proven &= part.is_scalar()
            || part.is_never()
            || part.is_str()
            || part.is_tuple()
            || part.is_array()
            || part.is_slice()
            || part.as_raw_ptr().is_some()
            || part.as_type_param(db).is_some()
            || region_free_adt;
    });
    proven
}

pub(super) fn of(
    sema: &Semantics<'_, RootDatabase>,
    source: &SourceFile,
    span: Span,
) -> Result<Answer, Reason> {
    let initializer = super::answer::node::<ast::Expr>(source, span).ok_or(Reason::NoNode)?;
    for node in initializer.syntax().descendants() {
        let output = if let Some(call) = ast::MethodCallExpr::cast(node.clone()) {
            let function = sema.resolve_method_call(&call).ok_or(Reason::Unresolved)?;
            function.ret_type(sema.db)
        } else if let Some(call) = ast::CallExpr::cast(node.clone()) {
            let callee = call.expr().ok_or(Reason::NoNode)?;
            let callable = sema
                .resolve_expr_as_callable(&callee)
                .ok_or(Reason::Unresolved)?;
            callable.as_function().map_or_else(
                || callable.return_type(sema.db),
                |function| function.ret_type(sema.db),
            )
        } else if ast::MacroExpr::can_cast(node.kind()) {
            return Err(Reason::Unresolved);
        } else {
            continue;
        };
        if !without_regions(sema.db, &output) {
            return Ok(Answer::Holds(false));
        }
    }
    Ok(Answer::Holds(true))
}
