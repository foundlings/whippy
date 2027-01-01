use ra_ap_hir::{Adt, HasSource, Type};
use ra_ap_syntax::{AstNode, ast};

use crate::extraction::Sema;

pub fn has_pointer_debug(sema: &Sema<'_>, ty: &Type<'_>) -> bool {
    has_pointer_debug_at(sema, ty, 0)
}

fn has_pointer_debug_at(sema: &Sema<'_>, ty: &Type<'_>, depth: usize) -> bool {
    if depth >= 32 {
        return false;
    }
    if ty.is_raw_ptr() || ty.is_fn() {
        return true;
    }
    if let Some(inner) = ty.as_reference_inner().or_else(|| ty.as_slice()) {
        return has_pointer_debug_at(sema, &inner, depth + 1);
    }
    if ty.is_array() {
        return ty
            .type_arguments()
            .any(|argument| has_pointer_debug_at(sema, &argument, depth + 1));
    }
    let Some(adt) = ty.as_adt() else {
        return false;
    };
    if !has_derived_debug(sema, adt) {
        return false;
    }
    ty.fields(sema.db)
        .into_iter()
        .map(|(_, field_type)| field_type)
        .chain(ty.tuple_fields(sema.db))
        .any(|field_type| has_pointer_debug_at(sema, &field_type, depth + 1))
}

fn has_derived_debug(sema: &Sema<'_>, adt: Adt) -> bool {
    let source = match adt {
        Adt::Struct(item) => item.source(sema.db).map(|source| source.value.syntax().clone()),
        Adt::Enum(item) => item.source(sema.db).map(|source| source.value.syntax().clone()),
        Adt::Union(item) => item.source(sema.db).map(|source| source.value.syntax().clone()),
    };
    let Some(source) = source else {
        return false;
    };
    source.children().filter_map(ast::Attr::cast).any(|attribute| {
        attribute.syntax().text().to_string().contains("derive")
            && attribute.syntax().text().to_string().contains("Debug")
    })
}
