use ra_ap_hir::{Adt, HasAttrs, HasVisibility, ModuleDef, PathResolution, Variant};
use ra_ap_syntax::{AstNode, SourceFile, ast};
use whippy_evidence::{Answer, Reason, RecordFields, Span};

pub(crate) fn of(
    sema: &crate::extraction::Sema<'_>,
    source: &SourceFile,
    span: Span,
) -> Result<Answer, Reason> {
    let pattern = crate::answer::node::<ast::RecordPat>(source, span).ok_or(Reason::NoNode)?;
    let path = pattern.path().ok_or(Reason::NoNode)?;
    let resolution = sema.resolve_path(&path).ok_or(Reason::Unresolved)?;
    let typed = sema
        .type_of_pat(&ast::Pat::RecordPat(pattern.clone()))
        .ok_or(Reason::UnknownType)?
        .original;
    if typed.contains_unknown() {
        return Err(Reason::UnknownType);
    }
    let Some(adt) = typed.as_adt() else {
        return Err(Reason::Unresolved);
    };
    let scope = sema.scope(pattern.syntax()).ok_or(Reason::Unresolved)?;

    let variant = match resolution {
        PathResolution::Def(ModuleDef::EnumVariant(variant)) => {
            if Adt::Enum(variant.parent_enum(sema.db)) != adt {
                return Err(Reason::Unresolved);
            }
            Variant::EnumVariant(variant)
        },
        PathResolution::Def(ModuleDef::Adt(Adt::Struct(def))) if adt == Adt::Struct(def) => {
            Variant::Struct(def)
        },
        PathResolution::Def(ModuleDef::TypeAlias(_)) => match adt {
            Adt::Struct(def) => Variant::Struct(def),
            _ => return Err(Reason::Unresolved),
        },
        _ => return Err(Reason::Unresolved),
    };
    let written = pattern
        .record_pat_field_list()
        .ok_or(Reason::NoNode)?
        .fields()
        .map(|field| {
            sema.resolve_record_pat_field(&field)
                .map(|(declared, _)| declared)
                .ok_or(Reason::Unresolved)
        });
    classify(sema, scope.module(), variant, written)
}

pub(crate) fn classify(
    sema: &crate::extraction::Sema<'_>,
    module: ra_ap_hir::Module,
    variant: Variant,
    written: impl Iterator<Item = Result<ra_ap_hir::Field, Reason>>,
) -> Result<Answer, Reason> {
    let db = sema.db;
    let local = variant.module(db).krate(db) == module.krate(db);
    let non_exhaustive = match variant {
        Variant::Struct(def) => def.attrs(db).is_non_exhaustive(),
        Variant::EnumVariant(def) => def.attrs(db).is_non_exhaustive(),
        Variant::Union(_) => return Err(Reason::Unresolved),
    };
    let mut listed = std::collections::HashSet::new();
    for field in written {
        if !listed.insert(field?) {
            return Err(Reason::Unresolved);
        }
    }
    let mut required = !local && non_exhaustive;
    let mut missing = Vec::new();
    for field in variant.fields(db) {
        if !field.is_visible_from(db, module) {
            required = true;
        } else if !listed.remove(&field) {
            missing.push(
                field
                    .name(db)
                    .display_no_db(module.krate(db).edition(db))
                    .to_string(),
            );
        }
    }
    if !listed.is_empty() {
        return Err(Reason::Unresolved);
    }
    let result = match (missing.is_empty(), required) {
        (false, true) => RecordFields::MissingWithRest(missing),
        (false, false) => RecordFields::Missing(missing),
        (true, true) => RecordFields::Required,
        (true, false) if !non_exhaustive && matches!(variant, Variant::Struct(_)) => {
            RecordFields::CompleteStruct
        },
        (true, false) => RecordFields::CompleteOther,
    };
    Ok(Answer::RecordFields(result))
}
