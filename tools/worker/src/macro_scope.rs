//! Textual scope of macro_rules declarations.
use ra_ap_vfs::FileId;
use ra_ap_hir::{
    HasSource, HirFileId, Macro, ModuleDef, PathResolution, SemanticsScope, ScopeDef, Semantics,
};
use ra_ap_ide_db::RootDatabase;
use ra_ap_syntax::{AstNode, ast};

/// A block's item scope can include a macro_rules declaration after this call.
/// Only recover an unambiguous prelude macro, never guess between other imports.
pub fn visible(
    sema: &Semantics<'_, RootDatabase>,
    call: &ast::MacroCall,
    resolved: Macro,
) -> Option<Macro> {
    visible_in(sema, call, resolved, ast::StmtList::can_cast)
}

/// For checks that only inspect macro identity, include later module declarations.
/// The expansion itself still belongs to the originally resolved macro.
pub(crate) fn written_macro(
    sema: &Semantics<'_, RootDatabase>,
    call: &ast::MacroCall,
) -> Option<Macro> {
    visible_in(sema, call, sema.resolve_macro_call(call)?, |kind| {
        ast::StmtList::can_cast(kind)
            || ast::SourceFile::can_cast(kind)
            || ast::ItemList::can_cast(kind)
    })
}

fn visible_in(
    sema: &Semantics<'_, RootDatabase>,
    call: &ast::MacroCall,
    resolved: Macro,
    scope_kind: impl Fn(ra_ap_syntax::SyntaxKind) -> bool,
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
            scope_kind(parent.kind())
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

/// A call elsewhere in an expansion does not establish its result shape.
pub(crate) fn boolean_call(
    sema: &Semantics<'_, RootDatabase>,
    file: FileId,
    call: &ast::MacroCall,
) -> Result<bool, whippy_evidence::Reason> {
    use whippy_evidence::Reason;

    let item = sema.resolve_macro_call(call).ok_or(Reason::Unresolved)?;
    if visible(sema, call, item) != Some(item) {
        return Err(Reason::Unresolved);
    }
    if item.is_proc_macro() || local(sema, item, file).is_none() {
        return Ok(false);
    }
    let root = sema
        .expand_macro_call(call)
        .ok_or(Reason::Unresolved)?
        .value;
    let expr = root
        .descendants()
        .find_map(ast::Expr::cast)
        .ok_or(Reason::NoNode)?;
    if root.text_range() != expr.syntax().text_range() {
        return Ok(false);
    }
    let expr = crate::vector::unparen(expr).ok_or(Reason::NoNode)?;
    if !matches!(expr, ast::Expr::CallExpr(_)) {
        return Ok(false);
    }
    Ok(sema
        .type_of_expr(&expr)
        .ok_or(Reason::UnknownType)?
        .original
        .is_bool())
}

/// Resolve a local in an operand parsed outside its macro expansion.
pub(crate) fn binding<'db>(
    scope: &SemanticsScope<'db>,
    path: &ast::Path,
) -> Option<ra_ap_hir::Local<'db>> {
    if let Some(PathResolution::Local(local)) = scope.speculative_resolve(path) {
        return Some(local);
    }
    // Parsed fragments lack the hygiene context of a template's local.
    // Only use a unique visible local for a bare identifier.
    if path.qualifier().is_some() || path.coloncolon_token().is_some() {
        return None;
    }
    let name = path.segment()?.name_ref()?;
    let mut locals = Vec::new();
    scope.process_all_names(&mut |key, def| {
        if key.as_str() == name.text()
            && let ra_ap_hir::ScopeDef::Local(local) = def
        {
            locals.push(local);
        }
    });
    let [local] = locals.as_slice() else {
        return None;
    };
    Some(*local)
}
