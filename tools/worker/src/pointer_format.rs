//! Follow only fields exposed by standard derived Debug implementations.
use ra_ap_hir::{HasSource, Impl, ModuleDef, Type};
use crate::extraction::Sema;

pub fn has_pointer_debug<'db>(sema: &Sema<'db>, ty: &Type<'db>) -> bool {
    let mut remaining = 256;
    contains_pointer(sema, ty, &mut Vec::new(), &mut remaining)
}

fn contains_pointer<'db>(
    sema: &Sema<'db>,
    ty: &Type<'db>,
    ancestors: &mut Vec<Type<'db>>,
    remaining: &mut usize,
) -> bool {
    if *remaining == 0 || ancestors.len() >= 32 {
        return false;
    }
    *remaining -= 1;
    let ty = ty.strip_references();
    if ty.is_raw_ptr() || ty.is_fn() {
        return true;
    }
    if ancestors.contains(&ty) {
        return false;
    }
    let db = sema.db;
    let fields = if let Some(element) = ty
        .as_slice()
        .or_else(|| ty.as_array(db).map(|(element, _)| element))
    {
        vec![element]
    } else if ty.is_tuple() {
        ty.tuple_fields(db)
    } else if ty.as_adt().is_some()
        && Impl::all_for_type(db, ty.clone())
            .into_iter()
            .any(|implementation| {
                implementation.trait_(db).is_some_and(|trait_| {
                    crate::definition::builtin_path(db, ModuleDef::Trait(trait_)).as_deref()
                        == Some("fmt::Debug")
                }) && implementation
                    .source_with_range(db)
                    .is_some_and(|source| source.value.1.is_none())
            })
    {
        ty.fields(db).into_iter().map(|(_, field)| field).collect()
    } else {
        return false;
    };
    ancestors.push(ty);
    let found = fields
        .iter()
        .any(|field| contains_pointer(sema, field, ancestors, remaining));
    ancestors.pop();
    found
}
