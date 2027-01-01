use ra_ap_hir::{Crate, ModuleDef};
use ra_ap_syntax::{AstNode, SourceFile, ast};
use whippy_evidence::{Answer, Reason, Span};

use crate::{answer::node, extraction::Sema};

pub fn of(sema: &Sema<'_>, source: &SourceFile, span: Span) -> Result<Answer, Reason> {
    let name = node::<ast::Name>(source, span).ok_or(Reason::NoNode)?;
    let item = name
        .syntax()
        .ancestors()
        .find_map(|ancestor| {
            ast::Struct::cast(ancestor.clone()).map(|item| (item.syntax().clone(), 0))
                .or_else(|| ast::Enum::cast(ancestor.clone()).map(|item| (item.syntax().clone(), 1)))
                .or_else(|| ast::Union::cast(ancestor.clone()).map(|item| (item.syntax().clone(), 2)))
                .or_else(|| ast::TypeAlias::cast(ancestor).map(|item| (item.syntax().clone(), 3)))
        })
        .ok_or(Reason::NoNode)?;
    let ty = match item.1 {
        0 => sema.to_def(&ast::Struct::cast(item.0).ok_or(Reason::NoNode)?)
            .map(|adt| adt.ty(sema.db)),
        1 => sema.to_def(&ast::Enum::cast(item.0).ok_or(Reason::NoNode)?)
            .map(|adt| adt.ty(sema.db)),
        2 => sema.to_def(&ast::Union::cast(item.0).ok_or(Reason::NoNode)?)
            .map(|adt| adt.ty(sema.db)),
        _ => sema.to_def(&ast::TypeAlias::cast(item.0).ok_or(Reason::NoNode)?)
            .map(|alias| alias.ty(sema.db)),
    }
    .ok_or(Reason::Unresolved)?;
    let core = Crate::core(sema.db).ok_or(Reason::Unresolved)?;
    let error_trait = core
        .modules(sema.db)
        .into_iter()
        .flat_map(|module| module.scope(sema.db, None))
        .filter_map(|(_, definition)| match definition {
            ra_ap_hir::ScopeDef::ModuleDef(ModuleDef::Trait(trait_)) => Some(trait_),
            _ => None,
        })
        .find(|trait_| {
            ModuleDef::Trait(*trait_)
                .canonical_path(sema.db, core.edition(sema.db))
                .as_deref()
                == Some("error::Error")
        });
    let Some(error_trait) = error_trait else {
        return Err(Reason::Unresolved);
    };
    Ok(Answer::Holds(ty.impls_trait(sema.db, error_trait, &[])))
}
