//! Recover caller-written invocations for unsafe operations produced by local macros.

use ra_ap_hir::{HirFileId, MacroKind, Semantics};
use ra_ap_ide_db::RootDatabase;
use ra_ap_syntax::{AstNode, SyntaxNode, TextRange, ast};
use whippy_evidence::Reason;

/// Return the written local macro invocation responsible for an expanded operation.
pub fn invocation(
    sema: &Semantics<'_, RootDatabase>,
    source: HirFileId,
    node: &SyntaxNode,
) -> Result<TextRange, Reason> {
    if sema.original_range_opt(node).is_some() {
        return Err(Reason::Unresolved);
    }

    let parent = sema
        .hir_file_for(node)
        .call_node(sema.db)
        .ok_or(Reason::Unresolved)?;
    let _parent_root = sema.parse_or_expand(parent.file_id);
    let call = ast::MacroCall::cast(parent.value).ok_or(Reason::Unresolved)?;
    let item = sema.resolve_macro_call(&call).ok_or(Reason::Unresolved)?;
    if item.is_proc_macro()
        || item.kind(sema.db) != MacroKind::Declarative
        || crate::macro_scope::visible(sema, &call, item) != Some(item)
    {
        return Err(Reason::Unresolved);
    }

    let HirFileId::FileId(source_file) = source else {
        return Err(Reason::Unresolved);
    };
    if crate::macro_scope::local(sema, item, source_file.file_id(sema.db)).is_none() {
        return Err(Reason::Unresolved);
    }
    let written = sema
        .original_range_opt(call.syntax())
        .ok_or(Reason::Unresolved)?;
    if written.file_id != source_file {
        return Err(Reason::Unresolved);
    }
    Ok(written.range)
}
