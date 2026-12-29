//! The part of a semantic type that rules distinguish.
use ra_ap_hir::{Adt, ModuleDef, Type as Semantic};
use ra_ap_ide_db::RootDatabase;
use whippy_evidence::Type;

pub fn convert(db: &RootDatabase, ty: &Semantic<'_>, depth: u8) -> Type {
    convert_with_listed(db, ty, depth, None)
}

pub fn convert_with_listed(
    db: &RootDatabase,
    ty: &Semantic<'_>,
    depth: u8,
    listed: Option<&crate::listed::Listed>,
) -> Type {
    let Some(next) = depth.checked_sub(1) else {
        return Type::Unknown;
    };
    if ty.is_unknown() {
        return Type::Unknown;
    }
    if ty.is_never() {
        return Type::Never;
    }
    if let Some((inner, _)) = ty.as_reference() {
        return Type::Reference(Box::new(convert_with_listed(db, &inner, next, listed)));
    }
    if let Some(builtin) = ty.as_builtin() {
        let name = builtin.name().as_str().to_owned();
        return if ty.is_int_or_uint() {
            Type::Integer(name)
        } else if builtin.is_float() {
            Type::Float(name)
        } else {
            Type::Other
        };
    }
    let Some(adt) = ty.as_adt() else {
        return Type::Other;
    };
    if matches!(adt, Adt::Enum(item) if item.variants(db).is_empty()) {
        return Type::EmptyEnum;
    }
    let krate = adt.module(db).krate(db);
    let Some(canonical) = ModuleDef::Adt(adt).canonical_path(db, krate.edition(db)) else {
        return Type::Other;
    };
    let path = listed
        .and_then(|paths| paths.path_of(db, ModuleDef::Adt(adt)))
        .map_or_else(
            || {
                // These guards have crate-relative names shared by unrelated dependencies.
                if matches!(
                    canonical.as_str(),
                    "mutex::MutexGuard" | "rwlock::RwLockReadGuard" | "rwlock::RwLockWriteGuard"
                ) && krate
                    .display_name(db)
                    .is_some_and(|name| name.canonical_name().as_str() == "lock_api")
                {
                    format!("lock_api::{canonical}")
                } else {
                    canonical
                }
            },
            str::to_owned,
        );
    Type::Adt {
        origin: crate::definition::origin(db, krate),
        path,
        arguments: ty
            .type_arguments()
            .map(|argument| convert_with_listed(db, &argument, next, listed))
            .collect(),
    }
}
