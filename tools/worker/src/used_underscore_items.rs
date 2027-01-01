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
    Ok(module.krate() == scope.krate())
}

fn foreign_function(sema: &Sema<'_>, function: ra_ap_hir::Function) -> Result<bool, Reason> {
    let source = sema.source(function).ok_or(Reason::Unresolved)?;
    Ok(source
        .value
        .syntax()
        .ancestors()
        .any(|ancestor| ancestor.kind() == SyntaxKind::EXTERN_BLOCK))
}

fn path_of(sema: &Sema<'_>, source: &SourceFile, span: Span) -> Result<Answer, Reason> {
    let expression = node::<ast::PathExpr>(source, span).ok_or(Reason::NoNode)?;
    let path = expression.path().ok_or(Reason::NoNode)?;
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
        Some(PathResolution::Local(_)) => return Ok(Answer::Holds(false)),
        None => return Err(Reason::Unresolved),
    };
    if !matches!(
        item,
        ModuleDef::Function(_)
            | ModuleDef::Adt(_)
            | ModuleDef::EnumVariant(_)
            | ModuleDef::Const(_)
            | ModuleDef::Static(_)
    ) || !local(sema, item, expression.syntax())?
    {
        return Ok(Answer::Holds(false));
    }
    if let ModuleDef::Function(function) = item
        && foreign_function(sema, function)?
    {
        return Ok(Answer::Holds(false));
    }
    Ok(Answer::Holds(true))
}

pub(crate) fn of(
    sema: &Sema<'_>,
    source: &SourceFile,
    span: Span,
) -> Result<Answer, Reason> {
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
            local(sema, item, call.syntax())? && !foreign_function(sema, function)?,
        ));
    }
    path_of(sema, source, span)
}
