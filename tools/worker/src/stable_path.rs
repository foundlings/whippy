use ra_ap_hir::{HasSource, ModuleDef, PathResolution};
use ra_ap_syntax::{AstNode, SyntaxNode, ast};
use whippy_evidence::Reason;

/// Resolve a path to the source definition of a builtin item.
///
/// Re-exports resolve to the original HIR definition, so source attributes are
/// read from the defining item rather than from the written import path.
pub(crate) fn definition(
    sema: &crate::extraction::Sema<'_>,
    path: &ast::Path,
) -> Result<Option<SyntaxNode>, Reason> {
    let resolution = sema.resolve_path(path).ok_or(Reason::Unresolved)?;
    let PathResolution::Def(definition) = resolution else {
        return Ok(None);
    };
    let Some(module) = definition.module(sema.db) else {
        return Ok(None);
    };
    if !module.krate(sema.db).is_builtin(sema.db) {
        return Ok(None);
    }
    if let ModuleDef::Adt(adt) = definition
        && matches!(adt.name(sema.db).as_str(), "CStr" | "CString")
    {
        return Ok(None);
    }
    let source = match definition {
        ModuleDef::Function(item) => item
            .source(sema.db)
            .map(|source| source.value.syntax().clone()),
        ModuleDef::Adt(item) => item
            .source(sema.db)
            .map(|source| source.value.syntax().clone()),
        ModuleDef::EnumVariant(item) => item
            .source(sema.db)
            .map(|source| source.value.syntax().clone()),
        ModuleDef::Const(item) => item
            .source(sema.db)
            .map(|source| source.value.syntax().clone()),
        ModuleDef::Static(item) => item
            .source(sema.db)
            .map(|source| source.value.syntax().clone()),
        ModuleDef::Trait(item) => item
            .source(sema.db)
            .map(|source| source.value.syntax().clone()),
        ModuleDef::TypeAlias(item) => item
            .source(sema.db)
            .map(|source| source.value.syntax().clone()),
        ModuleDef::Module(_) | ModuleDef::BuiltinType(_) | ModuleDef::Macro(_) => return Ok(None),
    };
    source.map(Some).ok_or(Reason::Unresolved)
}
