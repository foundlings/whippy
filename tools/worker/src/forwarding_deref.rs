//! Clippy-only warnings for callables reached through overloaded dereference.
use ra_ap_hir::{CallableKind, GenericDef, ModuleDef, Semantics, Type};
use ra_ap_ide_db::RootDatabase;
use ra_ap_syntax::{AstNode, ast};
use whippy_evidence::Reason;

type Sema<'db> = Semantics<'db, RootDatabase>;

/// Only follow concrete wrappers. A generic target substitution may change
/// which lifetimes the call permits.
pub fn static_pointer<'db>(sema: &Sema<'db>, ty: &Type<'db>, output: &Type<'db>) -> bool {
    let db = sema.db;
    let mut wrapper = false;
    for step in ty.strip_reference().autoderef(db) {
        if let Some(adt) = step.as_adt() {
            if !GenericDef::Adt(adt).params(db).is_empty() {
                return false;
            }
            wrapper = true;
        } else {
            return wrapper
                && step.as_callable(db).is_some_and(|callable| {
                    matches!(callable.kind(), CallableKind::FnPtr)
                        && callable.n_params() == 0
                        && callable.return_type(db) == *output
                });
        }
    }
    false
}

pub fn lazy_map<'db>(
    sema: &Sema<'db>,
    wrapper: &ast::ClosureExpr,
    ty: &Type<'db>,
    argument: &ast::Expr,
    output: &Type<'db>,
) -> Result<bool, Reason> {
    let db = sema.db;
    let Some(adt) = ty.as_adt() else {
        return Ok(false);
    };
    let krate = adt.module(db).krate(db);
    if !krate.is_builtin(db)
        || ModuleDef::Adt(adt)
            .canonical_path(db, krate.edition(db))
            .as_deref()
            != Some("cell::lazy::LazyCell")
    {
        return Ok(false);
    }
    let Some(call) = wrapper
        .syntax()
        .parent()
        .and_then(ast::ArgList::cast)
        .and_then(|list| list.syntax().parent())
        .and_then(ast::MethodCallExpr::cast)
    else {
        return Ok(false);
    };
    if call.name_ref().is_none_or(|name| name.text() != "map")
        || !crate::definition::builtin_trait_method(
            db,
            sema.resolve_method_call(&call).ok_or(Reason::Unresolved)?,
            "iter::traits::iterator::Iterator",
        )
    {
        return Ok(false);
    }
    let target = ty.autoderef(db).nth(1).ok_or(Reason::UnknownType)?;
    let Some(callback) = target.as_callable(db) else {
        return Ok(false);
    };
    let input = sema.type_of_expr(argument).ok_or(Reason::UnknownType)?;
    Ok(matches!(callback.kind(), CallableKind::Closure(_))
        && callback.n_params() == 1
        && callback
            .params(db)
            .first()
            .is_some_and(|param| param.ty() == &input.original)
        && callback.return_type(db) == *output)
}
