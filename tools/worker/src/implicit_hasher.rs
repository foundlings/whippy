use crate::{answer::node, definition, iterator_maps::Sema};
use ra_ap_hir::{HasVisibility, ModuleDef, Type, Visibility};
use ra_ap_syntax::{AstNode, SourceFile, ast};
use whippy_evidence::{Answer, Reason, Span};

fn standard_collection(sema: &Sema<'_>, ty: &Type<'_>) -> bool {
    let ty = ty.strip_references();
    let Some(adt) = ty.as_adt() else {
        return false;
    };
    matches!(
        definition::builtin_path(sema.db, ModuleDef::Adt(adt)).as_deref(),
        Some("collections::hash::map::HashMap" | "collections::hash::set::HashSet")
    )
}

pub(crate) fn of(sema: &Sema<'_>, source: &SourceFile, span: Span) -> Result<Answer, Reason> {
    let written = node::<ast::Type>(source, span).ok_or(Reason::NoNode)?;
    let ty = sema.resolve_type(&written).ok_or(Reason::UnknownType)?;
    if ty.is_unknown() || ty.contains_unknown() {
        return Err(Reason::UnknownType);
    }
    if let Some(implementation) = written.syntax().ancestors().find_map(ast::Impl::cast) {
        let implementation = sema.to_def(&implementation).ok_or(Reason::Unresolved)?;
        let Some(trait_) = implementation.trait_(sema.db) else {
            return Ok(Answer::Holds(false));
        };
        let db = sema.db;
        return Ok(Answer::Holds(
            trait_.visibility(db) == Visibility::Public
                && trait_
                    .module(db)
                    .path_to_root(db)
                    .into_iter()
                    .all(|module| {
                        module.parent(db).is_none() || module.visibility(db) == Visibility::Public
                    })
                && standard_collection(sema, &ty),
        ));
    }
    Ok(Answer::Holds(standard_collection(sema, &ty)))
}

pub fn constructor(
    sema: &Sema<'_>,
    source: &SourceFile,
    span: Span,
    parameter: Span,
) -> Result<Answer, Reason> {
    let written = node::<ast::Type>(source, parameter).ok_or(Reason::NoNode)?;
    let ty = sema.resolve_type(&written).ok_or(Reason::UnknownType)?;
    let call = node::<ast::Expr>(source, span).ok_or(Reason::NoNode)?;
    let output = sema
        .type_of_expr(&call)
        .ok_or(Reason::UnknownType)?
        .original;
    if ty.contains_unknown() || output.contains_unknown() {
        return Err(Reason::UnknownType);
    }
    Ok(Answer::Holds(
        ty == output && standard_collection(sema, &ty),
    ))
}
