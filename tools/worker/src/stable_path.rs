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
    let krate = definition.krate(sema.db);
    if !krate.is_builtin(sema.db) {
        return Ok(None);
    }

    let canonical = definition.canonical_path(sema.db, krate.edition(sema.db));
    if matches!(canonical.as_deref(), Some("ffi::c_str::CStr" | "ffi::c_str::CString")) {
        return Ok(None);
    }

    let source = match definition {
        ModuleDef::Function(item) => sema.source(item).map(|source| source.value.syntax().clone()),
        ModuleDef::Adt(item) => sema.source(item).map(|source| source.value.syntax().clone()),
        ModuleDef::EnumVariant(item) => {
            sema.source(item).map(|source| source.value.syntax().clone())
        }
        ModuleDef::Const(item) => sema.source(item).map(|source| source.value.syntax().clone()),
        ModuleDef::Static(item) => sema.source(item).map(|source| source.value.syntax().clone()),
        ModuleDef::Trait(item) => sema.source(item).map(|source| source.value.syntax().clone()),
        ModuleDef::TypeAlias(item) => sema.source(item).map(|source| source.value.syntax().clone()),
        ModuleDef::Module(_) | ModuleDef::BuiltinType(_) | ModuleDef::Macro(_) => return Ok(None),
    };
    source.map(Some).ok_or(Reason::Unresolved)
}
