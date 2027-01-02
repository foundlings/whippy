//! Collect caller-written unsafe calls that survive a macro expansion.

use ra_ap_hir::{HirFileId, MacroKind, Semantics};
use ra_ap_ide_db::RootDatabase;
use ra_ap_syntax::{AstNode, TextRange, ast};
use whippy_evidence::Reason;

type Sema<'db> = Semantics<'db, RootDatabase>;

/// Allow only resolved built-ins and same-file declarative macros.
pub fn validate(sema: &Sema<'_>, call: &ast::MacroCall) -> Result<(), Reason> {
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

    if visible != item || sema.expand_macro_call(call).is_none() {
        return Err(Reason::Unresolved);
    }
    Ok(())
}

/// Deduplicate operations by their original arguments, never expansion offsets.
pub fn written(
    sema: &Sema<'_>,
    source: HirFileId,
    node: &ra_ap_syntax::SyntaxNode,
) -> Result<TextRange, Reason> {
    let Some(mapped) = sema.original_range_opt(node) else {
        return crate::unsafe_generated::invocation(sema, source, node);
    };
    if HirFileId::FileId(mapped.file_id) != source {
        return Err(Reason::Unresolved);
    }
    Ok(mapped.range)
}
