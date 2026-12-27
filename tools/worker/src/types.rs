//! The part of a semantic type that rules distinguish.
use ra_ap_hir::{Adt, ModuleDef, Type as Semantic};
use ra_ap_ide_db::RootDatabase;
use whippy_evidence::Type;

pub fn convert(db: &RootDatabase, ty: &Semantic<'_>, depth: u8) -> Type {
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
        return Type::Reference(Box::new(convert(db, &inner, next)));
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
    let Some(path) = ModuleDef::Adt(adt).canonical_path(db, krate.edition(db)) else {
        return Type::Other;
    };
    Type::Adt {
        origin: crate::definition::origin(db, krate),
        path,
        arguments: ty
            .type_arguments()
            .map(|argument| convert(db, &argument, next))
            .collect(),
    }
}
