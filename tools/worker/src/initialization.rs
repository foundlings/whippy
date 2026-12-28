//! Validity of uninitialized values. Walk field types, never array elements.
use ra_ap_hir::{Adt, GenericDef, GenericParam, ModuleDef, Semantics, Type};
use ra_ap_ide_db::RootDatabase;
use ra_ap_syntax::{SourceFile, ast};
use whippy_evidence::{Answer, InitTarget, Reason, Span};

use crate::definition::builtin_path;

pub(crate) fn answer(
    sema: &Semantics<'_, RootDatabase>,
    source: &SourceFile,
    span: Span,
    target: InitTarget,
) -> Result<Answer, Reason> {
    let db = sema.db;
    let expr = crate::answer::node::<ast::Expr>(source, span).ok_or(Reason::NoNode)?;
    let info = sema.type_of_expr(&expr).ok_or(Reason::UnknownType)?;
    let value = match target {
        InitTarget::Value => info.adjusted(),
        InitTarget::VectorElement => {
            let vec = info.original.strip_references();
            let adt = vec.as_adt().ok_or(Reason::UnknownType)?;
            if builtin_path(db, ModuleDef::Adt(adt)).as_deref() != Some("vec::Vec") {
                return Ok(Answer::Holds(false));
            }
            vec.type_arguments().next().ok_or(Reason::UnknownType)?
        },
    };
    let mut remaining = 128;
    requires_init(db, &value, 12, &mut remaining).map(Answer::Holds)
}

fn requires_init<'db>(
    db: &'db RootDatabase,
    ty: &Type<'db>,
    depth: u8,
    remaining: &mut u16,
) -> Result<bool, Reason> {
    let next = depth.checked_sub(1).ok_or(Reason::UnknownLayout)?;
    *remaining = remaining.checked_sub(1).ok_or(Reason::UnknownLayout)?;
    if ty.is_unknown() {
        return Err(Reason::UnknownType);
    }
    if ty.is_unit() || ty.is_never() {
        return Ok(false);
    }
    if ty.is_tuple() {
        for field in ty.tuple_fields(db) {
            if requires_init(db, &field, next, remaining)? {
                return Ok(true);
            }
        }
        return Ok(false);
    }
    if ty.is_array() {
        let (element, count) = ty.as_array(db).ok_or(Reason::UnknownLayout)?;
        return Ok(count != 0 && requires_init(db, &element, next, remaining)?);
    }
    let Some(adt) = ty.as_adt() else {
        // References, pointers and scalar values require initialization. An
        // unconstrained caller may instantiate a generic parameter with one.
        return Ok(true);
    };
    if matches!(
        builtin_path(db, ModuleDef::Adt(adt)).as_deref(),
        Some("mem::maybe_uninit::MaybeUninit" | "marker::PhantomData")
    ) {
        return Ok(false);
    }
    match adt {
        Adt::Struct(_) | Adt::Union(_) => {
            let union = matches!(adt, Adt::Union(_));
            for (_, field) in ty.fields(db) {
                let required = requires_init(db, &field, next, remaining)?;
                // A struct needs every field valid. A union needs one valid alternative.
                if required != union {
                    return Ok(required);
                }
            }
            Ok(union)
        },
        Adt::Enum(item) => {
            let mut inhabited = false;
            for variant in item.variants(db) {
                let fields = variant.fields(db);
                let mut payload = Vec::with_capacity(fields.len());
                for field in fields {
                    let field_ty = field.ty(db);
                    let actual = if let Some(param) = field_ty.as_type_param(db) {
                        GenericDef::Adt(adt)
                            .params(db)
                            .into_iter()
                            .filter_map(|p| match p {
                                GenericParam::TypeParam(p) => Some(p),
                                GenericParam::LifetimeParam(_) | GenericParam::ConstParam(_) => {
                                    None
                                },
                            })
                            .zip(ty.type_arguments())
                            .find_map(|(p, arg)| (p == param).then_some(arg))
                            .ok_or(Reason::UnknownType)?
                    } else {
                        field_ty
                    };
                    payload.push(actual);
                }
                if let [only] = payload.as_slice()
                    && (only.is_never()
                        || matches!(only.as_adt(), Some(Adt::Enum(e)) if e.num_variants(db) == 0))
                {
                    continue;
                }
                if inhabited {
                    return Ok(true);
                }
                inhabited = true;
                for field in payload {
                    if requires_init(db, &field, next, remaining)? {
                        return Ok(true);
                    }
                }
            }
            Ok(false)
        },
    }
}
