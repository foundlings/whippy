//! Identify the declaration parameter independently of its inferred substitution.
use ra_ap_hir::{Adt, Field, ModuleDef, PathResolution, Semantics};
use ra_ap_ide_db::RootDatabase;
use ra_ap_syntax::{
    AstNode,
    ast::{self, HasGenericParams, HasTypeBounds},
};
use whippy_evidence::Reason;

type Sema<'a> = Semantics<'a, RootDatabase>;

pub fn unbounded(declaration: &impl HasGenericParams) -> Result<ast::TypeParam, Reason> {
    let mut generics = declaration
        .generic_param_list()
        .ok_or(Reason::UnknownNumericOrigin)?
        .generic_params();
    let Some(ast::GenericParam::TypeParam(generic)) = generics.next() else {
        return Err(Reason::UnknownNumericOrigin);
    };
    if generics.next().is_some()
        || generic.type_bound_list().is_some()
        || generic.default_type().is_some()
        || declaration.where_clause().is_some()
    {
        return Err(Reason::UnknownNumericOrigin);
    }
    Ok(generic)
}

pub fn constructor_field(
    sema: &Sema<'_>,
    path: &ast::Path,
    resolution: PathResolution,
) -> Result<Field, Reason> {
    let db = sema.db;
    if path
        .syntax()
        .descendants()
        .any(|node| ast::GenericArgList::can_cast(node.kind()))
    {
        return Err(Reason::UnknownNumericOrigin);
    }
    let (generic, fields) = if let PathResolution::Def(ModuleDef::Adt(Adt::Struct(item))) =
        resolution
    {
        (
            unbounded(&sema.source(item).ok_or(Reason::Unresolved)?.value)?,
            item.fields(db),
        )
    } else if let PathResolution::Def(ModuleDef::EnumVariant(variant)) = resolution {
        let item = variant.parent_enum(db);
        // A variant can be reached through an alias that fixes the parent type.
        let qualifier = path.qualifier().ok_or(Reason::UnknownNumericOrigin)?;
        if !matches!(sema.resolve_path(&qualifier), Some(PathResolution::Def(ModuleDef::Adt(Adt::Enum(parent)))) if parent == item)
        {
            return Err(Reason::UnknownNumericOrigin);
        }
        (
            unbounded(&sema.source(item).ok_or(Reason::Unresolved)?.value)?,
            variant.fields(db),
        )
    } else {
        return Err(Reason::UnknownNumericOrigin);
    };
    let [field] = fields.as_slice() else {
        return Err(Reason::UnknownNumericOrigin);
    };
    let parameter = sema.to_def(&generic).ok_or(Reason::Unresolved)?;
    if field.ty(db).as_type_param(db) != Some(parameter) {
        return Err(Reason::UnknownNumericOrigin);
    }
    Ok(*field)
}
