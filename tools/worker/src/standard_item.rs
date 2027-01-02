use crate::{answer::node, definition, extraction::Sema};
use ra_ap_hir::{AsAssocItem, AssocItemContainer, MacroKind, ModuleDef, PathResolution};
use ra_ap_syntax::{AstNode, SourceFile, ast, ast::HasArgList, ast::HasGenericArgs};
use whippy_evidence::{Answer, Definition, Origin, Owner, Reason, Span, StandardItem};

pub fn of(
    sema: &Sema<'_>,
    source: &SourceFile,
    span: Span,
    expected: StandardItem,
) -> Result<Answer, Reason> {
    let resolved = if matches!(
        expected,
        StandardItem::OptionSomeBooleanMacro | StandardItem::ResultOkBooleanMacro
    ) {
        let call = node::<ast::MacroExpr>(source, span).ok_or(Reason::NoNode)?;
        boolean_variant_expansion(sema, &call)
    } else if let Some(call) = node::<ast::MethodCallExpr>(source, span) {
        Some(ModuleDef::Function(
            sema.resolve_method_call(&call).ok_or(Reason::Unresolved)?,
        ))
    } else if let Some(call) = node::<ast::CallExpr>(source, span) {
        let ast::Expr::PathExpr(callee) = call.expr().ok_or(Reason::NoNode)? else {
            return Ok(Answer::Holds(false));
        };
        match sema
            .resolve_path(&callee.path().ok_or(Reason::NoNode)?)
            .ok_or(Reason::Unresolved)?
        {
            PathResolution::Def(definition) => Some(definition),
            PathResolution::Local(_)
            | PathResolution::TypeParam(_)
            | PathResolution::ConstParam(_)
            | PathResolution::SelfType(_)
            | PathResolution::BuiltinAttr(_)
            | PathResolution::ToolModule(_)
            | PathResolution::DeriveHelper(_) => None,
        }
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

    let standard = |expected_path: &str, expected_name: &str| {
        let Some(ModuleDef::Function(function)) = resolved else {
            return false;
        };
        matches!(
            definition::function_definition(sema.db, function),
            Definition::Method { owner: Owner::Inherent { origin: Origin::Builtin, path }, name }
            if path == expected_path && name == expected_name
        )
    };
    let free = |expected_path: &str| {
        let Some(item @ ModuleDef::Function(function)) = resolved else {
            return false;
        };
        matches!(
            definition::function_definition(sema.db, function),
            Definition::Method {
                owner: Owner::Free,
                ..
            }
        ) && definition::builtin_path(sema.db, item).as_deref() == Some(expected_path)
    };
    let matches = match expected {
        StandardItem::BoolThen | StandardItem::BoolThenSome => {
            let call = node::<ast::MethodCallExpr>(source, span).ok_or(Reason::NoNode)?;
            let Some(ModuleDef::Function(method)) = resolved else {
                return Ok(Answer::Holds(false));
            };
            builtin_bool_then(sema, &call, method, expected)?
        },
        StandardItem::IntegerNextMultipleOf => {
            let Some(ModuleDef::Function(method)) = resolved else {
                return Ok(Answer::Holds(false));
            };
            let Some(item) = method.as_assoc_item(sema.db) else {
                return Ok(Answer::Holds(false));
            };
            matches!(item.container(sema.db), AssocItemContainer::Impl(owner)
                if owner.trait_(sema.db).is_none() && owner.self_ty(sema.db).is_int_or_uint())
                && method.name(sema.db).as_str() == "next_multiple_of"
                && method.module(sema.db).krate(sema.db).is_builtin(sema.db)
        },
        StandardItem::ComparisonMin => free("cmp::min"),
        StandardItem::ComparisonMax => free("cmp::max"),
        StandardItem::ProcessExit => free("process::exit"),
        StandardItem::MemoryDrop => free("mem::drop"),
        StandardItem::MemoryForget => free("mem::forget"),
        StandardItem::MemoryReplace => free("mem::replace"),
        StandardItem::MemorySwap => free("mem::swap"),
        StandardItem::MemoryUninitialized => free("mem::uninitialized"),
        StandardItem::MemoryZeroed => free("mem::zeroed"),
        StandardItem::MaybeUninitUninit => standard("mem::maybe_uninit::MaybeUninit", "uninit"),
        StandardItem::AssumeInit => standard("mem::maybe_uninit::MaybeUninit", "assume_init"),
        StandardItem::VecSetLen => standard("vec::Vec", "set_len"),
        StandardItem::VecNew => standard("vec::Vec", "new"),
        StandardItem::VecCapacity => standard("vec::Vec", "with_capacity"),
        StandardItem::VecReserve => standard("vec::Vec", "reserve"),
        StandardItem::BoxNew => standard("boxed::Box", "new"),
        StandardItem::SliceFromRef => free("slice::raw::from_ref"),
        StandardItem::DefaultMethod => matches!(
            resolved,
            Some(ModuleDef::Function(function))
                if function.name(sema.db).as_str() == "default"
                && definition::builtin_trait_method(sema.db, function, "default::Default")
        ),
        StandardItem::IteratorMethod => matches!(
            resolved,
            Some(ModuleDef::Function(function))
                if definition::builtin_trait_method(sema.db, function, "iter::traits::iterator::Iterator")
        ),
        StandardItem::SliceIsSortedByKey => matches!(
            resolved,
            Some(ModuleDef::Function(function))
                if function.module(sema.db).krate(sema.db).is_builtin(sema.db)
                    && function.name(sema.db).as_str() == "is_sorted_by_key"
                    && function.as_assoc_item(sema.db).is_some_and(|item|
                        matches!(item.container(sema.db), AssocItemContainer::Impl(owner)
                            if owner.trait_(sema.db).is_none() && owner.self_ty(sema.db).is_slice()))
        ),
        StandardItem::Identity => matches!(
            resolved,
            Some(definition @ ModuleDef::Function(_))
                if definition::builtin_path(sema.db, definition).as_deref() == Some("convert::identity")
        ),
        StandardItem::SizeOf | StandardItem::IntegerSizeOf => {
            let is_standard = matches!(
                resolved,
                Some(definition @ ModuleDef::Function(_))
                    if definition::builtin_path(sema.db, definition).as_deref() == Some("mem::size_of")
            );
            if !is_standard || expected == StandardItem::SizeOf {
                return Ok(Answer::Holds(is_standard));
            }
            let path = node::<ast::PathExpr>(source, span).ok_or(Reason::NoNode)?;
            let segment = path
                .path()
                .and_then(|path| path.segment())
                .ok_or(Reason::NoNode)?;
            let mut arguments = segment
                .generic_arg_list()
                .ok_or(Reason::NoNode)?
                .generic_args();
            let Some(ast::GenericArg::TypeArg(argument)) = arguments.next() else {
                return Ok(Answer::Holds(false));
            };
            if arguments.next().is_some() {
                return Ok(Answer::Holds(false));
            }
            let written = argument.ty().ok_or(Reason::NoNode)?;
            let Some(resolved_type) = sema.resolve_type(&written) else {
                return Err(Reason::UnknownType);
            };
            if resolved_type.contains_unknown() {
                return Err(Reason::UnknownType);
            }
            resolved_type.is_int_or_uint()
        },
        StandardItem::BuildHasherMethod => matches!(
            resolved,
            Some(ModuleDef::Function(function))
                if definition::builtin_trait_method(sema.db, function, "hash::BuildHasher")
        ),
        StandardItem::HashMethod => matches!(
            resolved,
            Some(ModuleDef::Function(function))
                if definition::builtin_trait_method(sema.db, function, "hash::Hash")
        ),
        StandardItem::HasherFinish => matches!(
            resolved,
            Some(ModuleDef::Function(function))
                if definition::builtin_trait_method(sema.db, function, "hash::Hasher")
        ),
        StandardItem::Into => {
            matches!(resolved,Some(ModuleDef::Function(function)) if definition::builtin_trait_method(sema.db,function,"convert::Into"))
        },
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
        StandardItem::OptionIsSome => standard("option::Option", "is_some"),
        StandardItem::OptionIsNone => standard("option::Option", "is_none"),
        StandardItem::OptionMap => standard("option::Option", "map"),
        StandardItem::OptionMapOr => standard("option::Option", "map_or"),
        StandardItem::OptionAndThen => standard("option::Option", "and_then"),
        StandardItem::OptionUnwrap => standard("option::Option", "unwrap"),
        StandardItem::OptionUnwrapUnchecked => standard("option::Option", "unwrap_unchecked"),
        StandardItem::DerefProjection => {
            let Some(ModuleDef::Function(function)) = resolved else {
                return Ok(Answer::Holds(false));
            };
            if let Some(call) = node::<ast::MethodCallExpr>(source, span) {
                let receiver = call.receiver().ok_or(Reason::NoNode)?;
                let steps = sema
                    .expr_adjustments(&receiver)
                    .ok_or(Reason::UnknownType)?;
                let [deref, borrow] = steps.as_slice() else {
                    return Ok(Answer::Holds(false));
                };
                if !matches!(deref.kind, ra_ap_hir::Adjust::Deref(None))
                    || !deref.source.is_reference()
                    || !matches!(
                        borrow.kind,
                        ra_ap_hir::Adjust::Borrow(ra_ap_hir::AutoBorrow::Ref(_))
                    )
                {
                    return Ok(Answer::Holds(false));
                }
            }
            match function.name(sema.db).as_str() {
                "deref" => definition::builtin_trait_method(sema.db, function, "ops::deref::Deref"),
                "deref_mut" => {
                    definition::builtin_trait_method(sema.db, function, "ops::deref::DerefMut")
                },
                name @ ("as_str" | "as_mut_str") => standard("string::String", name),
                name @ ("as_slice" | "as_mut_slice") => standard("vec::Vec", name),
                "as_c_str" => standard("ffi::c_str::CString", "as_c_str"),
                "as_os_str" => standard("ffi::os_str::OsString", "as_os_str"),
                "as_path" => standard("path::PathBuf", "as_path"),
                _ => false,
            }
        },
        StandardItem::OptionAsDeref => standard("option::Option", "as_deref"),
        StandardItem::OptionAsDerefMut => standard("option::Option", "as_deref_mut"),
        StandardItem::OptionTake => standard("option::Option", "take"),
        StandardItem::AsRef => matches!(
            resolved,
            Some(ModuleDef::Function(function))
                if definition::builtin_trait_method(sema.db, function, "convert::AsRef")
        ),
        StandardItem::AsMut => matches!(
            resolved,
            Some(ModuleDef::Function(function))
                if definition::builtin_trait_method(sema.db, function, "convert::AsMut")
        ),
        StandardItem::StringNew => standard("string::String", "new"),
        StandardItem::StringFrom => matches!(
            resolved,
            Some(ModuleDef::Function(function))
                if definition::builtin_trait_method(sema.db, function, "convert::From")
        ),
        StandardItem::CloneMethod => matches!(
            resolved,
            Some(ModuleDef::Function(function))
                if function.name(sema.db).as_str() == "clone"
                    && definition::builtin_trait_method(sema.db, function, "clone::Clone")
        ),
        StandardItem::ToOwned => matches!(
            resolved,
            Some(ModuleDef::Function(function))
                if definition::builtin_trait_method(sema.db, function, "borrow::ToOwned")
        ),
        StandardItem::ToString => matches!(
            resolved,
            Some(ModuleDef::Function(function))
                if definition::builtin_trait_method(sema.db, function, "string::ToString")
        ),
        StandardItem::ResultIsOk => standard("result::Result", "is_ok"),
        StandardItem::ResultIsErr => standard("result::Result", "is_err"),
        StandardItem::ResultUnwrap => standard("result::Result", "unwrap"),
        StandardItem::ResultUnwrapErr => standard("result::Result", "unwrap_err"),
        StandardItem::ResultUnwrapUnchecked => standard("result::Result", "unwrap_unchecked"),
        StandardItem::OptionSome
        | StandardItem::OptionSomeBooleanMacro
        | StandardItem::OptionNone
        | StandardItem::ResultOk
        | StandardItem::ResultOkBooleanMacro
        | StandardItem::ResultErr => {
            let Some(ModuleDef::EnumVariant(variant)) = resolved else {
                return Ok(Answer::Holds(false));
            };
            let parent = ModuleDef::Adt(variant.parent_enum(sema.db).into());
            let path = definition::builtin_path(sema.db, parent);
            matches!(
                (expected, path.as_deref(), variant.name(sema.db).as_str()),
                (
                    StandardItem::OptionSome | StandardItem::OptionSomeBooleanMacro,
                    Some("option::Option"),
                    "Some"
                ) | (StandardItem::OptionNone, Some("option::Option"), "None")
                    | (
                        StandardItem::ResultOk | StandardItem::ResultOkBooleanMacro,
                        Some("result::Result"),
                        "Ok"
                    )
                    | (StandardItem::ResultErr, Some("result::Result"), "Err")
            )
        },
    };

    Ok(Answer::Holds(matches))
}

fn boolean_variant_expansion(sema: &Sema<'_>, expr: &ast::MacroExpr) -> Option<ModuleDef> {
    let call = expr.macro_call()?;
    let item = sema.resolve_macro_call(&call)?;
    if item.kind(sema.db) != MacroKind::Declarative
        || item.module(sema.db).krate(sema.db) != sema.scope(call.syntax())?.krate()
    {
        return None;
    }
    let expanded = sema.expand_macro_call(&call)?;
    let ast::Expr::CallExpr(constructor) =
        crate::extraction::ungroup(ast::Expr::cast(expanded.value)?)?
    else {
        return None;
    };
    let mut args = constructor.arg_list()?.args();
    let ast::Expr::Literal(literal) = crate::extraction::ungroup(args.next()?)? else {
        return None;
    };
    if args.next().is_some() || !matches!(literal.kind(), ast::LiteralKind::Bool(_)) {
        return None;
    }
    let ast::Expr::PathExpr(callee) = constructor.expr()? else {
        return None;
    };
    let PathResolution::Def(variant @ ModuleDef::EnumVariant(_)) =
        sema.resolve_path(&callee.path()?)?
    else {
        return None;
    };
    Some(variant)
}

pub(crate) fn builtin_bool_then(
    sema: &Sema<'_>,
    call: &ast::MethodCallExpr,
    method: ra_ap_hir::Function,
    expected: StandardItem,
) -> Result<bool, Reason> {
    let expected_name = match expected {
        StandardItem::BoolThen => "then",
        StandardItem::BoolThenSome => "then_some",
        _ => return Ok(false),
    };
    Ok(method.name(sema.db).as_str() == expected_name
        && method.module(sema.db).krate(sema.db).is_builtin(sema.db)
        && sema
            .type_of_expr(&call.receiver().ok_or(Reason::NoNode)?)
            .ok_or(Reason::UnknownType)?
            .adjusted()
            .strip_references()
            .is_bool())
}
