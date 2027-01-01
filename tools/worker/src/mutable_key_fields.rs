//! Direct standard interior-mutable fields of local, nongeneric struct keys.
use ra_ap_hir::{Adt, ModuleDef, PathResolution, Semantics, Type};
use ra_ap_ide_db::RootDatabase;
use ra_ap_syntax::{SourceFile, ast};
use whippy_evidence::{Answer, Reason, Span};

use crate::answer::node;

fn adt(sema: &Semantics<'_, RootDatabase>, ty: &ast::Type) -> Option<Adt> {
    let ast::Type::PathType(path_type) = ty else {
        return None;
    };
    let path = path_type.path()?;
    let resolved = sema.resolve_path(&path)?;
    match resolved {
        PathResolution::Def(ModuleDef::Adt(adt)) => Some(adt),
        PathResolution::Def(ModuleDef::TypeAlias(alias)) => alias.ty(sema.db).as_adt(),
        PathResolution::Def(_)
        | PathResolution::Local(_)
        | PathResolution::TypeParam(_)
        | PathResolution::ConstParam(_)
        | PathResolution::SelfType(_)
        | PathResolution::BuiltinAttr(_)
        | PathResolution::ToolModule(_)
        | PathResolution::DeriveHelper(_) => None,
    }
}

fn standard_mutable(sema: &Semantics<'_, RootDatabase>, ty: &Type<'_>) -> Result<bool, Reason> {
    if ty.contains_unknown() {
        return Err(Reason::UnknownType);
    }
    Ok(ty
        .as_adt()
        .and_then(|adt| crate::definition::builtin_path(sema.db, ModuleDef::Adt(adt)))
        .is_some_and(|path| {
            // On recent toolchains AtomicUsize and its peers alias Atomic<T>.
            if path == "sync::atomic::Atomic" {
                return ty.type_arguments().next().is_some_and(|inner| {
                    inner.is_bool()
                        || inner
                            .as_builtin()
                            .is_some_and(|kind| kind.is_int() || kind.is_uint())
                });
            }
            matches!(
                path.as_str(),
                "cell::Cell"
                    | "cell::RefCell"
                    | "sync::atomic::AtomicBool"
                    | "sync::atomic::AtomicU8"
                    | "sync::atomic::AtomicU16"
                    | "sync::atomic::AtomicU32"
                    | "sync::atomic::AtomicU64"
                    | "sync::atomic::AtomicUsize"
                    | "sync::atomic::AtomicI8"
                    | "sync::atomic::AtomicI16"
                    | "sync::atomic::AtomicI32"
                    | "sync::atomic::AtomicI64"
                    | "sync::atomic::AtomicIsize"
            )
        }))
}

pub fn of(
    sema: &Semantics<'_, RootDatabase>,
    source: &SourceFile,
    span: Span,
) -> Result<Answer, Reason> {
    let written = node::<ast::Type>(source, span).ok_or(Reason::NoNode)?;
    let Some(adt) = adt(sema, &written) else {
        return Ok(Answer::Holds(false));
    };
    let Adt::Struct(record) = adt else {
        return Ok(Answer::Holds(false));
    };
    let krate = record.module(sema.db).krate(sema.db);
    if !krate.origin(sema.db).is_local() || !record.ty(sema.db).generic_params(sema.db).is_empty() {
        return Ok(Answer::Holds(false));
    }
    let key = record.ty(sema.db).strip_references();
    if key.contains_unknown() || !key.generic_params(sema.db).is_empty() {
        return Err(Reason::UnknownType);
    }
    for (_, field) in key.fields(sema.db) {
        if standard_mutable(sema, &field)? {
            return Ok(Answer::Holds(true));
        }
    }
    Ok(Answer::Holds(false))
}
