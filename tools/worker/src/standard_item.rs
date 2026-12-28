use crate::{answer::node, definition, extraction::Sema};
use ra_ap_hir::{ModuleDef, PathResolution};
use ra_ap_syntax::{SourceFile, ast};
use whippy_evidence::{Answer, Definition, Origin, Owner, Reason, Span, StandardItem};

pub fn of(
    sema: &Sema<'_>,
    source: &SourceFile,
    span: Span,
    expected: StandardItem,
) -> Result<Answer, Reason> {
    let resolved = if let Some(call) = node::<ast::MethodCallExpr>(source, span) {
        Some(ModuleDef::Function(
            sema.resolve_method_call(&call).ok_or(Reason::Unresolved)?,
        ))
    } else {
        let path = node::<ast::PathExpr>(source, span).ok_or(Reason::NoNode)?;
        let resolution = sema
            .resolve_path(&path.path().ok_or(Reason::NoNode)?)
            .ok_or(Reason::Unresolved)?;
        if let PathResolution::Def(definition) = resolution {
            Some(definition)
        } else {
            None
        }
    };

    let matches = match expected {
        StandardItem::IteratorMethod => matches!(
            resolved,
            Some(ModuleDef::Function(function))
                if definition::builtin_trait_method(sema.db, function, "iter::traits::iterator::Iterator")
        ),
        StandardItem::Identity => matches!(
            resolved,
            Some(definition @ ModuleDef::Function(_))
                if definition::builtin_path(sema.db, definition).as_deref() == Some("convert::identity")
        ),
        StandardItem::OptionIsSome
        | StandardItem::OptionIsNone
        | StandardItem::OptionMap
        | StandardItem::OptionMapOr
        | StandardItem::OptionAndThen
        | StandardItem::OptionUnwrap
        | StandardItem::OptionUnwrapUnchecked
        | StandardItem::ResultIsOk
        | StandardItem::ResultIsErr
        | StandardItem::ResultUnwrap
        | StandardItem::ResultUnwrapErr
        | StandardItem::ResultUnwrapUnchecked => {
            let (expected_path, name_to_match) = match expected {
                StandardItem::OptionIsSome => ("option::Option", "is_some"),
                StandardItem::OptionIsNone => ("option::Option", "is_none"),
                StandardItem::OptionMap => ("option::Option", "map"),
                StandardItem::OptionMapOr => ("option::Option", "map_or"),
                StandardItem::OptionAndThen => ("option::Option", "and_then"),
                StandardItem::OptionUnwrap => ("option::Option", "unwrap"),
                StandardItem::OptionUnwrapUnchecked => ("option::Option", "unwrap_unchecked"),
                StandardItem::ResultIsOk => ("result::Result", "is_ok"),
                StandardItem::ResultIsErr => ("result::Result", "is_err"),
                StandardItem::ResultUnwrap => ("result::Result", "unwrap"),
                StandardItem::ResultUnwrapErr => ("result::Result", "unwrap_err"),
                StandardItem::ResultUnwrapUnchecked => ("result::Result", "unwrap_unchecked"),
                _ => return Ok(Answer::Holds(false)),
            };
            let Some(ModuleDef::Function(function)) = resolved else {
                return Ok(Answer::Holds(false));
            };
            matches!(
                definition::function_definition(sema.db, function),
                Definition::Method { owner: Owner::Inherent { origin: Origin::Builtin, path }, name }
                    if path == expected_path && name == name_to_match
            )
        },
        StandardItem::OptionSome
        | StandardItem::OptionNone
        | StandardItem::ResultOk
        | StandardItem::ResultErr => {
            let Some(ModuleDef::EnumVariant(variant)) = resolved else {
                return Ok(Answer::Holds(false));
            };
            let parent = ModuleDef::Adt(variant.parent_enum(sema.db).into());
            let path = definition::builtin_path(sema.db, parent);
            matches!(
                (expected, path.as_deref(), variant.name(sema.db).as_str()),
                (StandardItem::OptionSome, Some("option::Option"), "Some")
                    | (StandardItem::OptionNone, Some("option::Option"), "None")
                    | (StandardItem::ResultOk, Some("result::Result"), "Ok")
                    | (StandardItem::ResultErr, Some("result::Result"), "Err")
            )
        },
    };

    Ok(Answer::Holds(matches))
}
