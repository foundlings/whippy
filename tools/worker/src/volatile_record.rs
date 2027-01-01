//! Resolve volatile operations and prove a concrete volatile-incompatible composite.
use crate::{
    answer::node,
    definition::builtin_path,
    iterator_maps::{Sema, function_of},
};
use ra_ap_hir::{Adt, ModuleDef, Type};
use ra_ap_syntax::{
    AstNode, SourceFile, ast,
    ast::{HasArgList, HasGenericParams},
};
use whippy_evidence::{Answer, Reason, Span};

fn pointee<'db>(sema: &Sema<'db>, expression: ast::Expr) -> Result<Option<Type<'db>>, Reason> {
    match expression {
        ast::Expr::MethodCallExpr(call) => {
            let method = sema.resolve_method_call(&call).ok_or(Reason::Unresolved)?;
            if !method.module(sema.db).krate(sema.db).is_builtin(sema.db)
                || !matches!(
                    method.name(sema.db).as_str(),
                    "read_volatile" | "write_volatile"
                )
            {
                return Ok(None);
            }
            let receiver = call.receiver().ok_or(Reason::NoNode)?;
            let ty = sema
                .type_of_expr(&receiver)
                .ok_or(Reason::UnknownType)?
                .original;
            if ty.contains_unknown() {
                return Err(Reason::UnknownType);
            }
            if let Some(inner) = ty.remove_raw_ptr() {
                return Ok(Some(inner));
            }
            if let Some(adt) = ty.as_adt()
                && builtin_path(sema.db, ModuleDef::Adt(adt)).as_deref()
                    == Some("ptr::non_null::NonNull")
            {
                return ty
                    .type_arguments()
                    .next()
                    .map(Some)
                    .ok_or(Reason::UnknownType);
            }
            Ok(None)
        },
        ast::Expr::CallExpr(call) => {
            let Some(function) = function_of(sema, &call.expr().ok_or(Reason::NoNode)?)? else {
                return Ok(None);
            };
            if !matches!(
                builtin_path(sema.db, ModuleDef::Function(function)).as_deref(),
                Some("ptr::read_volatile" | "ptr::write_volatile")
            ) {
                return Ok(None);
            }
            let arg = call
                .arg_list()
                .and_then(|args| args.args().next())
                .ok_or(Reason::NoNode)?;
            let ty = sema
                .type_of_expr(&arg)
                .ok_or(Reason::UnknownType)?
                .adjusted();
            ty.remove_raw_ptr().map(Some).ok_or(Reason::UnknownType)
        },
        _ => Err(Reason::NoNode),
    }
}

pub(crate) fn of(sema: &Sema<'_>, source: &SourceFile, span: Span) -> Result<Answer, Reason> {
    let expr = node::<ast::Expr>(source, span).ok_or(Reason::NoNode)?;
    let Some(ty) = pointee(sema, expr)? else {
        return Ok(Answer::Holds(false));
    };
    if ty.contains_unknown() {
        return Err(Reason::UnknownType);
    }
    match ty.as_adt() {
        Some(Adt::Struct(record)) => {
            if !record.repr(sema.db).is_some_and(|repr| repr.c())
                || sema
                    .source(record)
                    .ok_or(Reason::Unresolved)?
                    .value
                    .generic_param_list()
                    .is_some()
            {
                return Ok(Answer::Holds(false));
            }
            let mut integers = 0;
            for (_, field) in ty.fields(sema.db) {
                if field.contains_unknown() {
                    return Err(Reason::UnknownType);
                }
                if field.is_int_or_uint() {
                    integers += 1;
                }
            }
            if integers < 2 {
                return Ok(Answer::Holds(false));
            }
            Ok(Answer::VolatileRecord(
                record.name(sema.db).as_str().to_owned(),
            ))
        },
        Some(Adt::Enum(enumeration)) => {
            let owner = sema
                .scope(source.syntax())
                .ok_or(Reason::Unresolved)?
                .krate();
            if enumeration.module(sema.db).krate(sema.db) != owner {
                return Ok(Answer::Holds(false));
            }
            let written = sema.source(enumeration).ok_or(Reason::Unresolved)?.value;
            if written.generic_param_list().is_some() {
                return Ok(Answer::Holds(false));
            }
            let variants = enumeration.variants(sema.db);
            if variants.len() < 2 {
                return Ok(Answer::Holds(false));
            }
            let mut has_payload = false;
            for variant in variants {
                for field in variant.fields(sema.db) {
                    if field.ty(sema.db).contains_unknown() {
                        return Err(Reason::UnknownType);
                    }
                    has_payload = true;
                }
            }
            let repr = enumeration.repr(sema.db);
            let incompatible = if has_payload {
                !repr.is_some_and(|repr| repr.transparent())
            } else {
                repr.is_none()
            };
            if !incompatible {
                return Ok(Answer::Holds(false));
            }
            Ok(Answer::VolatileRecord(
                enumeration.name(sema.db).as_str().to_owned(),
            ))
        },
        Some(Adt::Union(_)) | None => Ok(Answer::Holds(false)),
    }
}
