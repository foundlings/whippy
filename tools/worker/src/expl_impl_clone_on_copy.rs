//! Resolve the written Clone impl and its same-file type for lint-level checks.
use crate::{answer::node, extraction::Sema};
use ra_ap_hir::{Adt, Impl, ModuleDef};
use ra_ap_syntax::{AstNode, SourceFile, ast, ast::HasGenericParams};
use whippy_evidence::{Answer, Reason, Span};

pub fn of(sema: &Sema<'_>, source: &SourceFile, at: Span) -> Result<Answer, Reason> {
    let syntax = node::<ast::Impl>(source, at).ok_or(Reason::NoNode)?;
    let implementation = sema.to_def(&syntax).ok_or(Reason::Unresolved)?;
    let db = sema.db;
    let clone_trait = implementation.trait_(db).ok_or(Reason::Unresolved)?;
    if implementation.is_negative(db)
        || crate::definition::builtin_path(db, ModuleDef::Trait(clone_trait)).as_deref()
            != Some("clone::Clone")
    {
        return Ok(Answer::Spans(Vec::new()));
    }
    let ty = implementation.self_ty(db);
    if ty.contains_unknown() {
        return Err(Reason::UnknownType);
    }
    let Some((adt, arguments)) = ty.as_adt_with_args() else {
        return Ok(Answer::Spans(Vec::new()));
    };
    if matches!(adt, Adt::Union(_))
        || arguments
            .iter()
            .flatten()
            .any(|arg| !arg.impls_trait(db, clone_trait, &[]))
    {
        return Ok(Answer::Spans(Vec::new()));
    }
    let declaration = sema.source(adt).ok_or(Reason::NoNode)?;
    if declaration.file_id != sema.hir_file_for(source.syntax()) {
        return Err(Reason::NoNode);
    }
    let has_parameters = declaration.value.generic_param_list().is_some_and(|list| {
        list.generic_params()
            .any(|param| !matches!(param, ast::GenericParam::LifetimeParam(_)))
    });
    if (ty.is_packed(db) && has_parameters)
        || declaration
            .value
            .syntax()
            .descendants()
            .filter_map(ast::RecordField::cast)
            .any(|field| field.unsafe_token().is_some())
    {
        return Ok(Answer::Spans(Vec::new()));
    }
    // A generic Clone impl can admit more types than the Copy impl.
    if !ty.is_copy(db)
        && !(has_parameters
            && Impl::all_in_crate(db, implementation.module(db).krate(db))
                .into_iter()
                .any(|candidate| {
                    !candidate.is_negative(db)
                        && candidate.self_ty(db).as_adt() == Some(adt)
                        && candidate.trait_(db).is_some_and(|tr| {
                            crate::definition::builtin_path(db, ModuleDef::Trait(tr)).as_deref()
                                == Some("marker::Copy")
                        })
                }))
    {
        return Ok(Answer::Spans(Vec::new()));
    }
    let range = sema
        .original_range_opt(declaration.value.syntax())
        .ok_or(Reason::NoNode)?
        .range;
    Ok(Answer::Spans(vec![Span {
        start: range.start().into(),
        end: range.end().into(),
    }]))
}
