use ra_ap_hir::{ModuleDef, PathResolution, Semantics};
use ra_ap_ide_db::RootDatabase;
use ra_ap_syntax::{AstNode, SourceFile, SyntaxKind, ast};
use whippy_evidence::{Answer, Reason, Span};

use crate::answer::node;

type Sema<'db> = Semantics<'db, RootDatabase>;

fn local(
    sema: &Sema<'_>,
    item: ModuleDef,
    syntax: &ra_ap_syntax::SyntaxNode,
) -> Result<bool, Reason> {
    let scope = sema.scope(syntax).ok_or(Reason::Unresolved)?;
    let Some(module) = item.module(sema.db) else {
        return Ok(false);
    };
    Ok(module.krate(sema.db) == scope.krate())
}

fn excluded(sema: &Sema<'_>, item: ModuleDef) -> Result<bool, Reason> {
    use ra_ap_hir::Adt;
    let node = match item {
        ModuleDef::Function(def) => sema
            .source(def)
            .ok_or(Reason::Unresolved)?
            .value
            .syntax()
            .clone(),
        ModuleDef::Const(def) => sema
            .source(def)
            .ok_or(Reason::Unresolved)?
            .value
            .syntax()
            .clone(),
        ModuleDef::Static(def) => sema
            .source(def)
            .ok_or(Reason::Unresolved)?
            .value
            .syntax()
            .clone(),
        ModuleDef::EnumVariant(def) => sema
            .source(def)
            .ok_or(Reason::Unresolved)?
            .value
            .syntax()
            .clone(),
        ModuleDef::Adt(Adt::Struct(def)) => sema
            .source(def)
            .ok_or(Reason::Unresolved)?
            .value
            .syntax()
            .clone(),
        ModuleDef::Adt(Adt::Union(def)) => sema
            .source(def)
            .ok_or(Reason::Unresolved)?
            .value
            .syntax()
            .clone(),

        _ => return Ok(true),
    };
    Ok(node
        .ancestors()
        .any(|ancestor| ancestor.kind() == SyntaxKind::EXTERN_BLOCK)
        || node.children().filter_map(ast::Attr::cast).any(|attr| {
            crate::underscore_binding::suppresses(attr, "clippy::used_underscore_items")
        }))
}

fn path_of(sema: &Sema<'_>, source: &SourceFile, span: Span) -> Result<Answer, Reason> {
    let path = node::<ast::PathExpr>(source, span)
        .and_then(|expr| expr.path())
        .or_else(|| node::<ast::RecordExpr>(source, span)?.path())
        .ok_or(Reason::NoNode)?;
    let reference = path
        .segment()
        .and_then(|segment| segment.name_ref())
        .ok_or(Reason::NoNode)?;
    let name = reference.text();
    let name = name.strip_prefix("r#").unwrap_or(name);
    if !name.starts_with('_') || name.starts_with("__") {
        return Ok(Answer::Holds(false));
    }
    let item = match sema.resolve_path(&path) {
        Some(PathResolution::Def(item)) => item,
        Some(_) => return Ok(Answer::Holds(false)),
        None => return Err(Reason::Unresolved),
    };
    Ok(Answer::Holds(
        local(sema, item, path.syntax())? && !excluded(sema, item)?,
    ))
}

pub(crate) fn of(sema: &Sema<'_>, source: &SourceFile, span: Span) -> Result<Answer, Reason> {
    if let Some(call) = node::<ast::MethodCallExpr>(source, span) {
        let name = call.name_ref().ok_or(Reason::NoNode)?;
        let text = name.text();
        let name = text.strip_prefix("r#").unwrap_or(text);
        if !name.starts_with('_') || name.starts_with("__") {
            return Ok(Answer::Holds(false));
        }
        let function = sema.resolve_method_call(&call).ok_or(Reason::Unresolved)?;
        let item = ModuleDef::Function(function);
        return Ok(Answer::Holds(
            local(sema, item, call.syntax())? && !excluded(sema, item)?,
        ));
    }
    path_of(sema, source, span)
}
