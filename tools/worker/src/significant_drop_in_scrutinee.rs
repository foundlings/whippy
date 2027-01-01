use crate::{answer::node, definition::builtin_path, extraction::Sema};
use ra_ap_hir::ModuleDef;
use ra_ap_syntax::{SourceFile, ast};
use whippy_evidence::{Answer, Reason, Span};

pub fn of(sema: &Sema<'_>, source: &SourceFile, span: Span) -> Result<Answer, Reason> {
    let call = node::<ast::MethodCallExpr>(source, span).ok_or(Reason::NoNode)?;
    let mut receiver = call.receiver().ok_or(Reason::NoNode)?;
    while let ast::Expr::FieldExpr(field) = receiver {
        receiver = field.expr().ok_or(Reason::NoNode)?;
    }
    let ast::Expr::MethodCallExpr(unwrap) = &receiver else {
        return Ok(Answer::Holds(false));
    };
    if !unwrap
        .name_ref()
        .is_some_and(|name| name.text() == "unwrap")
    {
        return Ok(Answer::Holds(false));
    }
    let guard = sema
        .type_of_expr(&receiver)
        .ok_or(Reason::UnknownType)?
        .original;
    if guard.contains_unknown() {
        return Err(Reason::UnknownType);
    }
    let path = guard
        .as_adt()
        .and_then(|adt| builtin_path(sema.db, ModuleDef::Adt(adt)));
    if !matches!(
        path.as_deref(),
        Some(
            "sync::MutexGuard"
                | "sync::RwLockReadGuard"
                | "sync::RwLockWriteGuard"
                | "sync::poison::mutex::MutexGuard"
                | "sync::poison::rwlock::RwLockReadGuard"
                | "sync::poison::rwlock::RwLockWriteGuard"
        )
    ) {
        return Ok(Answer::Holds(false));
    }
    let result = sema
        .type_of_expr(&ast::Expr::MethodCallExpr(call))
        .ok_or(Reason::UnknownType)?
        .original;
    if result.contains_unknown() {
        return Err(Reason::UnknownType);
    }
    Ok(Answer::Holds(
        result.is_bool()
            || result.is_int_or_uint()
            || result.as_builtin().is_some_and(|ty| ty.is_float()),
    ))
}
