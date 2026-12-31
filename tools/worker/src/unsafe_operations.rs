use std::collections::BTreeSet;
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
    let operations = sema.get_unsafe_ops_for_unsafe_block(block);
    let nested_blocks = block
        .syntax()
        .descendants()
        .filter_map(ast::BlockExpr::cast)
        .filter(|nested| nested.syntax() != block.syntax())
        .map(|nested| nested.syntax().text_range())
        .collect::<Vec<_>>();
    let count = operations
        .iter()
        .filter(|operation| {
            let range = operation.value.text_range();
            !nested_blocks
                .iter()
                .any(|nested| nested.contains_range(range))
        })
        .map(|operation| operation.value.text_range())
        .collect::<BTreeSet<_>>()
        .len();
    Ok(Answer::UnsafeOperations(count))
}
