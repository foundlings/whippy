//! Direct field visibility and marker identity for written struct fields.
use ra_ap_hir::{HasAttrs, HasVisibility, ModuleDef, Visibility};
use ra_ap_syntax::{AstNode, SourceFile, ast};
use whippy_evidence::{Answer, MarkerPolicy, Reason, Span};

use crate::{definition::builtin_path, extraction::Sema};

pub(super) fn of(
    sema: &Sema<'_>,
    source: &SourceFile,
    span: Span,
    policy: MarkerPolicy,
) -> Result<Answer, Reason> {
    let field = crate::answer::node::<ast::RecordField>(source, span).ok_or(Reason::NoNode)?;
    let db = sema.db;
    let definition = sema.to_def(&field).ok_or(Reason::Unresolved)?;
    let module = sema
        .scope(field.syntax())
        .ok_or(Reason::Unresolved)?
        .module();
    if definition.attrs(db).is_doc_hidden()
        || !module.path_to_root(db).into_iter().all(|module| {
            module.parent(db).is_none() || module.visibility(db) == Visibility::Public
        })
    {
        return Ok(Answer::Holds(false));
    }
    let ty = definition.ty(db);
    if ty.contains_unknown() {
        return Err(Reason::UnknownType);
    }
    let marker = ty
        .as_adt()
        .and_then(|adt| builtin_path(db, ModuleDef::Adt(adt)));
    let marker_name = match marker.as_deref() {
        Some("marker::PhantomData") => "PhantomData",
        Some("marker::PhantomPinned") => "PhantomPinned",
        _ => return Ok(Answer::Holds(true)),
    };
    let written_marker = matches!(field.ty(), Some(ast::Type::PathType(path))
        if path.path().and_then(|path| path.segment()).and_then(|segment| segment.name_ref())
            .is_some_and(|name| name.text() == marker_name));
    Ok(Answer::Holds(
        policy == MarkerPolicy::Written && !written_marker,
    ))
}
