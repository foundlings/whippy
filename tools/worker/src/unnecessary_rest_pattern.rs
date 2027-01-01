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
        return Ok(Answer::Holds(false));
    };
    let scope = sema.scope(pattern.syntax()).ok_or(Reason::Unresolved)?;
    let local = adt.module(sema.db).krate(sema.db) == scope.krate();
    let variant = match resolution {
        PathResolution::Def(ModuleDef::EnumVariant(variant)) => {
            if Adt::Enum(variant.parent_enum(sema.db)) != adt {
                return Ok(Answer::Holds(false));
            }
            Variant::EnumVariant(variant)
        },
        PathResolution::Def(ModuleDef::Adt(Adt::Struct(def))) if adt == Adt::Struct(def) => {
            Variant::Struct(def)
        },
        PathResolution::Def(ModuleDef::TypeAlias(_)) => match adt {
            Adt::Struct(def) => Variant::Struct(def),
            _ => return Ok(Answer::Holds(false)),
        },
        _ => return Ok(Answer::Holds(false)),
    };
    let fields = variant.fields(sema.db);
    let mut remaining = fields
        .iter()
        .copied()
        .collect::<std::collections::HashSet<_>>();
    for field in pattern
        .record_pat_field_list()
        .ok_or(Reason::NoNode)?
        .fields()
    {
        let (declared, _) = sema
            .resolve_record_pat_field(&field)
            .ok_or(Reason::Unresolved)?;
    if !declared.is_visible_from(sema.db, scope.module()) || !remaining.remove(&declared) {
            return Ok(Answer::Holds(false));
        }
    }
    let hidden = fields
        .iter()
        .any(|field| !field.is_visible_from(sema.db, scope.module()));
    let missing = fields
        .iter()
        .filter(|field| remaining.contains(field))
        .map(|field| field.name(sema.db).display(sema.db).to_string())
        .collect::<Vec<_>>();
    let non_exhaustive = match variant {
        Variant::Struct(def) => def.attrs(sema.db).is_non_exhaustive(),
        Variant::EnumVariant(def) => def.attrs(sema.db).is_non_exhaustive(),
    };
    let externally_non_exhaustive = !local && non_exhaustive;
    let result = if missing.is_empty() {
        if hidden || externally_non_exhaustive {
            RecordFields::Required
        } else if local && matches!(variant, Variant::Struct(_)) {
            RecordFields::CompleteStruct
        } else {
            RecordFields::CompleteOther
        }
    } else if hidden || externally_non_exhaustive {
        RecordFields::MissingWithRest(missing)
    } else {
        RecordFields::Missing(missing)
    };
    Ok(Answer::RecordFields(result))
}
