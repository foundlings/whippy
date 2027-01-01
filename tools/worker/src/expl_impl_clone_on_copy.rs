//! Evidence for explicit standard Clone implementations on Copy types.
use ra_ap_hir::{Adt, HasAttrs as _, Impl, LangItem, ModuleDef, Semantics, Trait};
use ra_ap_ide_db::RootDatabase;
use ra_ap_syntax::{AstNode, SyntaxKind, ast, ast::HasAttrs};
use whippy_evidence::{Answer, Reason, Span};

pub fn of(
    sema: &Semantics<'_, RootDatabase>,
    source: &ast::SourceFile,
    at: Span,
) -> Result<Answer, Reason> {
    let syntax = crate::answer::node::<ast::Impl>(source, at).ok_or(Reason::NoNode)?;
    let implementation = sema.to_def(&syntax).ok_or(Reason::Unresolved)?;
    if implementation.is_negative(sema.db) {
        return Ok(Answer::Spans(Vec::new()));
    }
    let Some(trait_ref) = implementation.trait_ref(sema.db) else {
        return Ok(Answer::Spans(Vec::new()));
    };
    let db = sema.db;
    if crate::definition::builtin_path(db, ModuleDef::Trait(trait_ref.trait_())).as_deref()
        != Some("clone::Clone")
    {
        return Ok(Answer::Spans(Vec::new()));
    }
    let ty = implementation.self_ty(db);
    let Some((adt, _)) = ty.as_adt_with_args() else {
        return Ok(Answer::Spans(Vec::new()));
    };
    if matches!(adt, Adt::Union(_)) || !copy_implemented(db, &implementation, adt, ty) {
        return Ok(Answer::Spans(Vec::new()));
    }
    let clone_trait = Trait::lang(db, implementation.module(db).krate(db), LangItem::Clone)
        .ok_or(Reason::Unresolved)?;
    if ty
        .generic_params(db)
        .iter()
        .any(|parameter| !parameter.ty(db).impls_trait(db, clone_trait, &[]))
    {
        return Ok(Answer::Spans(Vec::new()));
    }
    let Some(declaration) = sema.source(adt) else {
        return Ok(Answer::Spans(Vec::new()));
    };
    let declaration_file = sema.original_range(declaration.value.syntax()).file_id;
    let implementation_file = sema.original_range(syntax.syntax()).file_id;
    if declaration_file != implementation_file || not_derivable(&declaration.value) {
        return Ok(Answer::Spans(Vec::new()));
    }
    let Some(declaration) = sema.original_range_opt(declaration.value.syntax()) else {
        return Err(Reason::Unresolved);
    };
    Ok(Answer::Spans(vec![Span {
        start: declaration.start().into(),
        end: declaration.end().into(),
    }]))
}

fn copy_implemented(
    db: &RootDatabase,
    implementation: &Impl,
    adt: Adt,
    ty: ra_ap_hir::Type<'_>,
) -> bool {
    if ty.is_copy(db) {
        return true;
    }
    let Some(copy_trait) = Trait::lang(db, implementation.module(db).krate(db), LangItem::Copy)
    else {
        return false;
    };
    Impl::all_for_type(db, ty).into_iter().any(|candidate| {
        candidate.self_ty(db).as_adt() == Some(adt)
            && candidate
                .trait_ref(db)
                .is_some_and(|reference| reference.trait_() == copy_trait)
    })
}

fn not_derivable(declaration: &ast::Adt) -> bool {
    declaration.attrs().any(|attribute| {
        attribute.simple_name().as_deref() == Some("repr")
            && attribute.syntax().text().to_string().contains("packed")
            && declaration.syntax().text().to_string().contains("<")
    }) || declaration
        .syntax()
        .descendants_with_tokens()
        .filter_map(|element| element.into_token())
        .any(|token| token.kind() == SyntaxKind::UNSAFE_KW)
}
