use ra_ap_hir::{AsAssocItem, AssocItemContainer, ModuleDef, Semantics};
use ra_ap_ide_db::RootDatabase;
use ra_ap_syntax::{AstNode, SourceFile, ast};
use whippy_evidence::{Answer, Reason, Span};

use crate::answer::node;
use crate::candidate::Exported;

pub fn exported_function(
    sema: &Semantics<'_, RootDatabase>,
    source: &SourceFile,
    span: Span,
    known: &mut Exported,
) -> Result<Answer, Reason> {
    let name = node::<ast::Name>(source, span).ok_or(Reason::NoNode)?;
    let written = name
        .syntax()
        .parent()
        .and_then(ast::Fn::cast)
        .ok_or(Reason::NoNode)?;
    let function = sema.to_def(&written).ok_or(Reason::Unresolved)?;
    let exported = match function
        .as_assoc_item(sema.db)
        .map(|item| item.container(sema.db))
    {
        Some(AssocItemContainer::Trait(owner)) => known.contains(
            sema,
            function.module(sema.db).krate(sema.db),
            ModuleDef::Trait(owner),
        ),
        None | Some(AssocItemContainer::Impl(_)) => {
            crate::candidate::exported(sema, function, known)
        },
    };
    Ok(Answer::Holds(exported))
}

pub fn result_return(
    sema: &Semantics<'_, RootDatabase>,
    source: &SourceFile,
    span: Span,
) -> Result<Answer, Reason> {
    let written = node::<ast::Type>(source, span).ok_or(Reason::NoNode)?;
    let ty = sema.resolve_type(&written).ok_or(Reason::UnknownType)?;
    if ty.is_unknown() {
        return Err(Reason::UnknownType);
    }
    Ok(Answer::Holds(ty.as_adt().is_some_and(|adt| {
        crate::definition::builtin_path(sema.db, ModuleDef::Adt(adt)).as_deref()
            == Some("result::Result")
    })))
}
