//! Resolve inherent constants denoting a primitive integer bound.
use ra_ap_hir::{AsAssocItem, AssocItemContainer, ModuleDef, PathResolution, Semantics};
use ra_ap_ide_db::RootDatabase;
use ra_ap_syntax::{ast, SourceFile};
use whippy_evidence::{Answer, Reason, Span};

pub fn of(
    sema: &Semantics<'_, RootDatabase>,
    source: &SourceFile,
    span: Span,
) -> Result<Answer, Reason> {
    let expression = crate::answer::node::<ast::PathExpr>(source, span).ok_or(Reason::NoNode)?;
    let path = expression.path().ok_or(Reason::NoNode)?;
    let Some(PathResolution::Def(ModuleDef::Const(constant))) = sema.resolve_path(&path) else {
        return Ok(Answer::Holds(false));
    };
    let krate = constant.module(sema.db).krate(sema.db);
    let holds = krate.is_builtin(sema.db)
        && constant.name(sema.db).is_some_and(|name| matches!(name.as_str(), "MIN" | "MAX"))
        && constant.as_assoc_item(sema.db).is_some_and(|item| {
            matches!(item.container(sema.db), AssocItemContainer::Impl(implementation)
                if implementation.trait_(sema.db).is_none() && implementation.self_ty(sema.db).is_int_or_uint())
        });
    Ok(Answer::Holds(holds))
}
