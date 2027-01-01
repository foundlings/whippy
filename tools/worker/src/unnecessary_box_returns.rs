//! Resolve standard boxed return payloads and their known layouts.
use crate::{answer::node, definition::builtin_path};
use ra_ap_hir::{LangItem, Trait, ModuleDef, PathResolution, Semantics};
use ra_ap_ide_db::RootDatabase;
use ra_ap_syntax::{ast::HasGenericArgs, AstNode, SourceFile, ast};
use whippy_evidence::{Answer, Reason, Span};

const MAXIMUM_SIZE: u64 = 128;

pub fn of(
    sema: &Semantics<'_, RootDatabase>,
    source: &SourceFile,
    span: Span,
) -> Result<Answer, Reason> {
    let written = node::<ast::Type>(source, span).ok_or(Reason::NoNode)?;
    let Some(path_type) = ast::PathType::cast(written.syntax().clone()) else {
        return Ok(Answer::Listed(None));
    };
    let path = path_type.path().ok_or(Reason::NoNode)?;
    let resolution = sema.resolve_path(&path).ok_or(Reason::Unresolved)?;
    let PathResolution::Def(ModuleDef::Adt(box_type)) = resolution else {
        return Ok(Answer::Listed(None));
    };
    if builtin_path(sema.db, ModuleDef::Adt(box_type)).as_deref() != Some("boxed::Box") {
        return Ok(Answer::Listed(None));
    }
    let mut arguments = path
        .segment()
        .and_then(|segment| segment.generic_arg_list())
        .ok_or(Reason::NoNode)?
        .generic_args();
    let Some(ast::GenericArg::TypeArg(payload)) = arguments.next() else {
        return Ok(Answer::Listed(None));
    };
    if arguments.next().is_some() {
        return Ok(Answer::Listed(None));
    }
    let payload = payload.ty().ok_or(Reason::NoNode)?;
    let payload_type = sema
        .resolve_type(&payload)
        .filter(|ty| !ty.is_unknown())
        .or_else(|| {
            let ast::Type::PathType(path) = &payload else {
                return None;
            };
            let PathResolution::Def(ModuleDef::BuiltinType(primitive)) =
                sema.resolve_path(&path.path()?)?
            else {
                return None;
            };
            Some(primitive.ty(sema.db))
        })
        .ok_or(Reason::UnknownType)?;
    if payload_type.contains_unknown() {
        return Err(Reason::UnknownType);
    }
    let krate = sema
        .scope(payload.syntax())
        .ok_or(Reason::Unresolved)?
        .krate();
    let sized = Trait::lang(sema.db, krate, LangItem::Sized).ok_or(Reason::Unresolved)?;
    if !payload_type.impls_trait(sema.db, sized, &[]) {
        return Ok(Answer::Listed(None));
    }
    let layout = payload_type
        .layout(sema.db)
        .map_err(|_| Reason::UnknownLayout)?;
    if layout.size() > MAXIMUM_SIZE {
        return Ok(Answer::Listed(None));
    }
    let written_payload = payload.syntax().text().to_string();
    let payload_text = match ast::PathType::cast(payload.syntax().clone())
        .and_then(|payload| payload.path())
        .and_then(|path| sema.resolve_path(&path))
    {
        Some(PathResolution::Def(ModuleDef::Adt(adt)))
            if builtin_path(sema.db, ModuleDef::Adt(adt))
                .as_deref()
                .is_some_and(|path| path == "vec::Vec") =>
        {
            let arguments = ast::PathType::cast(payload.syntax().clone())
                .and_then(|payload| payload.path())
                .and_then(|path| path.segment())
                .and_then(|segment| segment.generic_arg_list())
                .ok_or(Reason::NoNode)?;
            format!("std::vec::Vec{}", arguments.syntax().text())
        },
        _ => written_payload,
    };
    Ok(Answer::Listed(Some(payload_text)))
}
