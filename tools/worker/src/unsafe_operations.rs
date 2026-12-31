use std::collections::HashSet;
use ra_ap_hir::Semantics;
use ra_ap_ide_db::RootDatabase;
use ra_ap_syntax::{AstNode, SourceFile, ast};
use whippy_evidence::{Answer, Reason, Span};

pub fn of(
    sema: &Semantics<'_, RootDatabase>,
    source: &SourceFile,
    span: Span,
) -> Result<Answer, Reason> {
    let block = crate::answer::node::<ast::BlockExpr>(source, span).ok_or(Reason::NoNode)?;
    if block.unsafe_token().is_none() {
        return Err(Reason::NoNode);
    }
    let expression = ra_ap_syntax::ast::Expr::from(block.clone());
    let info = sema.type_of_expr(&expression).ok_or(Reason::UnknownType)?;
    if info.original.contains_unknown() {
        return Err(Reason::UnknownType);
    }

    let nested_blocks = block
        .syntax()
        .descendants()
        .filter_map(ast::BlockExpr::cast)
        .filter(|nested| nested.unsafe_token().is_some() && nested.syntax() != block.syntax())
        .map(|nested| nested.syntax().text_range())
        .collect::<Vec<_>>();
    for node in block.syntax().descendants() {
        if nested_blocks
            .iter()
            .any(|range| range.contains_range(node.text_range()))
        {
            continue;
        }
        if let Some(call) = ast::CallExpr::cast(node.clone()) {
            let callee = call.expr().ok_or(Reason::NoNode)?;
            if sema.resolve_expr_as_callable(&callee).is_none() {
                sema.type_of_expr(&callee)
                    .ok_or(Reason::UnknownType)?
                    .original
                    .strip_references()
                    .as_callable(sema.db)
                    .ok_or(Reason::Unresolved)?;
            }
        }
        if let Some(call) = ast::MethodCallExpr::cast(node.clone()) {
            sema.resolve_method_call(&call).ok_or(Reason::Unresolved)?;
        }
        if let Some(reference) = ast::RefExpr::cast(node.clone())
            && reference.raw_token().is_some()
            && matches!(reference.expr(), Some(ast::Expr::FieldExpr(_)))
        {
            return Err(Reason::Unresolved);
        }
        if ast::MacroCall::can_cast(node.kind()) || ast::AsmExpr::can_cast(node.kind()) {
            return Err(Reason::Unresolved);
        }
    }
    let operations = sema.get_unsafe_ops_for_unsafe_block(block);
    let count = operations
        .iter()
        .filter(|operation| {
            let range = operation.value.text_range();
            !nested_blocks
                .iter()
                .any(|nested| nested.contains_range(range))
        })
        .map(|operation| operation.value.text_range())
        .collect::<HashSet<_>>()
        .len();
    Ok(Answer::UnsafeOperations(count))
}
