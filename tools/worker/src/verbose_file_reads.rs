//! Resolve direct standard file reads into buffers.
use ra_ap_hir::{AsAssocItem, AssocItemContainer, ModuleDef, Type};
use ra_ap_ide_db::RootDatabase;
use ra_ap_syntax::{AstNode, SourceFile, ast};
use whippy_evidence::{Answer, Reason, Span};

use crate::iterator_maps::Sema;

pub fn of(sema: &Sema<'_>, source: &SourceFile, span: Span) -> Result<Answer, Reason> {
    let call = crate::answer::node::<ast::MethodCallExpr>(source, span).ok_or(Reason::NoNode)?;
    let name = call.name_ref().ok_or(Reason::NoNode)?.text();
    if !matches!(name, "read_to_end" | "read_to_string") {
        return Ok(Answer::Holds(false));
    }
    let Some(ast::Expr::PathExpr(_)) = call.receiver() else {
        return Ok(Answer::Holds(false));
    };
    let function = sema.resolve_method_call(&call).ok_or(Reason::Unresolved)?;
    if function.name(sema.db).as_str() != name || !read_trait(sema.db, function) {
        return Ok(Answer::Holds(false));
    }
    let receiver = call.receiver().ok_or(Reason::NoNode)?;
    let ty = sema
        .type_of_expr(&receiver)
        .ok_or(Reason::UnknownType)?
        .adjusted()
        .strip_references();
    Ok(Answer::Holds(is_standard_file(sema.db, &ty)))
}

fn read_trait(db: &RootDatabase, function: ra_ap_hir::Function) -> bool {
    let Some(item) = function.as_assoc_item(db) else {
        return false;
    };
    let trait_ = match item.container(db) {
        AssocItemContainer::Trait(trait_) => Some(trait_),
        AssocItemContainer::Impl(implementation) => implementation.trait_(db),
    };
    trait_.is_some_and(|trait_| {
        trait_.module(db).krate(db).is_builtin(db)
            && ModuleDef::Trait(trait_)
                .canonical_path(db, trait_.module(db).krate(db).edition(db))
                .is_some_and(|path| matches!(path.as_str(), "io::Read" | "io::read::Read"))
    })
}

fn is_standard_file(db: &RootDatabase, ty: &Type<'_>) -> bool {
    let Some(adt) = ty.as_adt() else {
        return false;
    };
    let definition = ModuleDef::Adt(adt);
    definition.module(db).is_some_and(|module| {
        module.krate(db).is_builtin(db)
            && definition
                .canonical_path(db, module.krate(db).edition(db))
                .is_some_and(|path| matches!(path.as_str(), "fs::File" | "fs::file::File"))
    })
}
