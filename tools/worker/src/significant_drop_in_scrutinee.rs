use crate::{answer::node, definition::builtin_path, extraction::Sema};
use ra_ap_hir::ModuleDef;
use ra_ap_syntax::{SourceFile, ast};
use whippy_evidence::{Answer, Reason, Span};

pub fn of(sema: &Sema<'_>, source: &SourceFile, span: Span) -> Result<Answer, Reason> {
    let expression = match node::<ast::Expr>(source, span).ok_or(Reason::NoNode)? {
        ast::Expr::BinExpr(binary)
            if matches!(binary.op_kind(), Some(ast::BinaryOp::Assignment { .. })) =>
        {
            binary.lhs().ok_or(Reason::NoNode)?
        },
        other => other,
    };
    let mut receiver = match &expression {
        ast::Expr::FieldExpr(field) => field.expr(),
        ast::Expr::MethodCallExpr(call) => call.receiver(),
        _ => return Ok(Answer::Holds(false)),
    }
    .ok_or(Reason::NoNode)?;
    while let ast::Expr::FieldExpr(nested) = receiver {
        receiver = nested.expr().ok_or(Reason::NoNode)?;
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
        .type_of_expr(&expression)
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
