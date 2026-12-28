//! Resolve inherent integer bounds without evaluating the sysroot body.
use ra_ap_hir::{AsAssocItem, AssocItemContainer, ModuleDef, PathResolution, Semantics};
use ra_ap_ide_db::RootDatabase;
use ra_ap_syntax::{SourceFile, ast, ast::HasArgList};
use whippy_evidence::{Answer, Reason, Span};

pub(crate) fn of(
    sema: &Semantics<'_, RootDatabase>,
    source: &SourceFile,
    span: Span,
) -> Result<Answer, Reason> {
    let expr = crate::answer::node::<ast::Expr>(source, span).ok_or(Reason::NoNode)?;
    let (path, call) = if let ast::Expr::CallExpr(call) = expr {
        if call
            .arg_list()
            .ok_or(Reason::NoNode)?
            .args()
            .next()
            .is_some()
        {
            return Ok(Answer::Holds(false));
        }
        (call.expr().ok_or(Reason::NoNode)?, true)
    } else {
        (expr, false)
    };
    let ast::Expr::PathExpr(path) = path else {
        return Ok(Answer::Holds(false));
    };
    let db = sema.db;
    let path = path.path().ok_or(Reason::NoNode)?;
    let resolution = sema.resolve_path(&path).ok_or(Reason::Unresolved)?;
    let item = if let PathResolution::Def(ModuleDef::Const(item)) = resolution
        && !call
        && item
            .name(db)
            .is_some_and(|name| matches!(name.as_str(), "MIN" | "MAX"))
    {
        item.as_assoc_item(db)
    } else if let PathResolution::Def(ModuleDef::Function(item)) = resolution
        && call
        && matches!(item.name(db).as_str(), "min_value" | "max_value")
    {
        item.as_assoc_item(db)
    } else {
        None
    };
    let Some(AssocItemContainer::Impl(owner)) = item.map(|item| item.container(db)) else {
        return Ok(Answer::Holds(false));
    };
    Ok(Answer::Holds(
        owner.module(db).krate(db).is_builtin(db)
            && owner.trait_(db).is_none()
            && owner
                .self_ty(db)
                .as_builtin()
                .is_some_and(|ty| ty.is_int() || ty.is_uint()),
    ))
}
