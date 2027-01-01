use ra_ap_hir::{Adt, ModuleDef, PathResolution, Variant};
use ra_ap_syntax::{AstNode, SourceFile, ast};
use whippy_evidence::{Answer, Reason, Span};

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
    if adt.module(sema.db).krate(sema.db) != scope.krate() {
        return Ok(Answer::Holds(false));
    }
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
    let listed = pattern
        .record_pat_field_list()
        .ok_or(Reason::NoNode)?
        .fields()
        .map(|field| {
            field
                .name_ref()
                .map(|name| name.text().trim_start_matches("r#").to_owned())
                .ok_or(Reason::NoNode)
        })
        .collect::<Result<Vec<_>, _>>()?;
    let module = scope.module();
    let redundant = fields.iter().all(|field| {
        field.is_visible_from(sema.db, module)
            && listed
                .iter()
                .any(|name| name == field.name(sema.db).as_str())
    }) && listed.len() == fields.len();
    Ok(Answer::Holds(redundant))
}
