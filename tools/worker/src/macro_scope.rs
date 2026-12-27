//! Textual scope of block-local macro_rules declarations.
use ra_ap_vfs::FileId;
use ra_ap_hir::{HasSource, HirFileId, Macro, ModuleDef, ScopeDef, Semantics};
use ra_ap_ide_db::RootDatabase;
use ra_ap_syntax::{AstNode, ast};

/// A block's item scope can include a macro_rules declaration after this call.
/// Only recover an unambiguous prelude macro, never guess between other imports.
pub fn visible(
    sema: &Semantics<'_, RootDatabase>,
    call: &ast::MacroCall,
    resolved: Macro,
) -> Option<Macro> {
    let db = sema.db;
    if !resolved.module(db).krate(db).origin(db).is_local()
        || call.path()?.qualifier().is_some()
        || call.path()?.coloncolon_token().is_some()
    {
        return Some(resolved);
    }
    let HirFileId::FileId(file) = sema.hir_file_for(call.syntax()) else {
        return Some(resolved);
    };
    let Some(declaration) = local(sema, resolved, file.file_id(db)) else {
        return Some(resolved);
    };
    if declaration.syntax().text_range().start() <= call.syntax().text_range().start()
        || !declaration.syntax().parent().is_some_and(|parent| {
            ast::StmtList::can_cast(parent.kind())
                && parent
                    .text_range()
                    .contains_range(call.syntax().text_range())
        })
    {
        return Some(resolved);
    }
    let wanted = resolved.name(db);
    let mut alternatives = Vec::new();
    sema.scope(call.syntax())?
        .process_all_names(&mut |name, definition| {
            if name == wanted
                && let ScopeDef::ModuleDef(ModuleDef::Macro(item)) = definition
                && item != resolved
                && !alternatives.contains(&item)
            {
                alternatives.push(item);
            }
        });
    let [item] = alternatives.as_slice() else {
        return None;
    };
    item.module(db).krate(db).is_builtin(db).then_some(*item)
}

/// Only real macro_rules definitions in the queried file can supply reported spans.
pub fn local(
    sema: &Semantics<'_, RootDatabase>,
    item: Macro,
    file: FileId,
) -> Option<ast::MacroRules> {
    let source = item.source(sema.db)?;
    let HirFileId::FileId(definition) = source.file_id else {
        return None;
    };
    if definition.file_id(sema.db) != file {
        return None;
    }
    let ast::Macro::MacroRules(template) = source.value.left()? else {
        return None;
    };
    Some(template)
}
