//! Collect caller-written unsafe calls that survive a macro expansion.
use std::collections::HashSet;

use ra_ap_hir::{CallableKind, HirFileId, MacroKind, Semantics};
use ra_ap_ide_db::RootDatabase;
use ra_ap_syntax::{AstNode, TextRange, ast};
use whippy_evidence::Reason;

type Sema<'db> = Semantics<'db, RootDatabase>;

/// Add source ranges of direct unsafe calls written in the macro's arguments.
///
/// Expansion-only calls have no exact caller mapping and are excluded. Repeated
/// macro substitutions map to the same caller range and are deduplicated.
pub fn collect(
    sema: &Sema<'_>,
    call: &ast::MacroCall,
    ranges: &mut HashSet<TextRange>,
) -> Result<(), Reason> {
    collect_inner(sema, call, ranges, 5)
}

fn collect_inner(
    sema: &Sema<'_>,
    call: &ast::MacroCall,
    ranges: &mut HashSet<TextRange>,
    depth: u8,
) -> Result<(), Reason> {
    let remaining = depth.checked_sub(1).ok_or(Reason::Unresolved)?;
    let item = sema.resolve_macro_call(call).ok_or(Reason::Unresolved)?;
    let visible = crate::macro_scope::visible(sema, call, item).ok_or(Reason::Unresolved)?;
    let standard = visible.module(sema.db).krate(sema.db).is_builtin(sema.db)
        && matches!(visible.name(sema.db).as_str(), "format" | "assert_eq");
    let local = if let HirFileId::FileId(file) = sema.hir_file_for(call.syntax()) {
        crate::macro_scope::local(sema, visible, file.file_id(sema.db)).is_some()
            && visible.kind(sema.db) == MacroKind::Declarative
    } else {
        false
    };
    if !standard && !local {
        return Err(Reason::Unresolved);
    }

    let source_file = sema.original_range(call.syntax()).file_id;
    let tree = call.token_tree().ok_or(Reason::Unresolved)?;
    let argument_origin = sema.original_range(tree.syntax());
    if argument_origin.file_id != source_file {
        return Err(Reason::Unresolved);
    }
    let arguments = argument_origin.range;
    let expansion = sema.expand_macro_call(call).ok_or(Reason::Unresolved)?.value;
    for node in expansion.descendants() {
        if let Some(expression) = ast::CallExpr::cast(node.clone()) {
            if let Some(range) = mapped_written(sema, &source_file, arguments, expression.syntax()) {
                let callee = expression.expr().ok_or(Reason::Unresolved)?;
                let callable = sema.resolve_expr_as_callable(&callee).ok_or(Reason::Unresolved)?;
                if matches!(callable.kind(), CallableKind::Function(function) if function.is_unsafe(sema.db)) {
                    ranges.insert(range);
                }
            }
        }
        if let Some(expression) = ast::MethodCallExpr::cast(node.clone()) {
            if let Some(range) = mapped_written(sema, &source_file, arguments, expression.syntax()) {
                let function = sema.resolve_method_call(&expression).ok_or(Reason::Unresolved)?;
                if function.is_unsafe(sema.db) {
                    ranges.insert(range);
                }
            }
        }
        if let Some(nested) = ast::MacroCall::cast(node)
            && sema.original_range_opt(nested.syntax()).is_some_and(|origin| {
                origin.file_id == source_file && arguments.contains_range(origin.range)
            })
        {
            collect_inner(sema, &nested, ranges, remaining)?;
        }
    }
    Ok(())
}

fn mapped_written(
    sema: &Sema<'_>,
    file: &ra_ap_hir::HirFileId,
    arguments: TextRange,
    node: &ra_ap_syntax::SyntaxNode,
) -> Option<TextRange> {
    let origin = sema.original_range_opt(node)?;
    (origin.file_id == *file && arguments.contains_range(origin.range))
        .then_some(origin.range)
}
