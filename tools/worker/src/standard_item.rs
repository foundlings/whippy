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
        StandardItem::SizeOf => matches!(
            resolved,
            Some(definition @ ModuleDef::Function(_))
                if definition::builtin_path(sema.db, definition).as_deref() == Some("mem::size_of")
        ),
        StandardItem::TryFrom | StandardItem::TryInto => {
            let Some(ModuleDef::Function(function)) = resolved else {
                return Ok(Answer::Holds(false));
            };
            let trait_path = if expected == StandardItem::TryFrom {
                "convert::TryFrom"
            } else {
                "convert::TryInto"
            };
            definition::builtin_trait_method(sema.db, function, trait_path)
        },
        StandardItem::OptionIsSome | StandardItem::OptionUnwrap => {
            let name_to_match = if expected == StandardItem::OptionIsSome {
                "is_some"
            } else {
                "unwrap"
            };
            let Some(ModuleDef::Function(function)) = resolved else {
                return Ok(Answer::Holds(false));
            };
            matches!(
                definition::function_definition(sema.db, function),
                Definition::Method { owner: Owner::Inherent { origin: Origin::Builtin, path }, name }
                    if path == "option::Option" && name == name_to_match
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
