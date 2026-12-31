use ra_ap_hir::{ModuleDef, PathResolution, ScopeDef, Semantics};
use ra_ap_ide_db::RootDatabase;
use ra_ap_syntax::{AstNode, SourceFile, ast};
use whippy_evidence::{Answer, Reason, Span};

use crate::answer::node;
use crate::expansion::Context;

type Sema<'db> = Semantics<'db, RootDatabase>;

fn imports_macro(
    sema: &Sema<'_>,
    tree: &ast::UseTree,
    parent: ra_ap_hir::Module,
) -> Result<bool, Reason> {
    let path = tree.path().ok_or(Reason::NoNode)?;
    let resolution = sema.resolve_path(&path).ok_or(Reason::Unresolved)?;
    if matches!(resolution, PathResolution::Def(ModuleDef::Macro(_))) {
        return Ok(true);
    }
    let PathResolution::Def(ModuleDef::Module(module)) = resolution else {
        return Ok(false);
    };
    Ok(module
        .scope(sema.db, Some(parent))
        .iter()
        .any(|(_, item)| matches!(item, ScopeDef::ModuleDef(ModuleDef::Macro(_)))))
}

pub fn of(
    sema: &Sema<'_>,
    context: &Context<'_>,
    source: &SourceFile,
    span: Span,
) -> Result<Answer, Reason> {
    let item = node::<ast::Item>(source, span).ok_or(Reason::NoNode)?;
    let containing_module = item
        .syntax()
        .ancestors()
        .skip(1)
        .filter_map(ast::Module::cast)
        .find(|module| module.item_list().is_some())
        .ok_or(Reason::NoNode)?;
    let parent = sema.to_def(&containing_module).ok_or(Reason::Unresolved)?;
    let krate = parent.krate(sema.db);
    let mut exported = context.exported.borrow_mut();
    let parent_is_exported = exported
        .externally_contains(sema, krate, ModuleDef::Module(parent))
        .ok_or(Reason::Unresolved)?;
    if parent.parent(sema.db).is_none() || parent_is_exported {
        return Ok(Answer::Holds(false));
    }

    let item_is_exported = if let Some(function) = ast::Fn::cast(item.syntax().clone()) {
        let function = sema.to_def(&function).ok_or(Reason::Unresolved)?;
        exported
            .externally_contains(sema, krate, ModuleDef::Function(function))
            .ok_or(Reason::Unresolved)?
    } else if let Some(module) = ast::Module::cast(item.syntax().clone()) {
        let module = sema.to_def(&module).ok_or(Reason::Unresolved)?;
        exported
            .externally_contains(sema, krate, ModuleDef::Module(module))
            .ok_or(Reason::Unresolved)?
    } else if let Some(import) = ast::Use::cast(item.syntax().clone()) {
        let tree = import.use_tree().ok_or(Reason::NoNode)?;
        if imports_macro(sema, &tree, parent)? {
            return Ok(Answer::Holds(false));
        }
        false
    } else {
        return Err(Reason::NoNode);
    };
    Ok(Answer::Holds(!item_is_exported && !parent_is_exported))
}
