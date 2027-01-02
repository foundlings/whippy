use crate::{answer::node, definition::builtin_path, extraction::Sema};
use ra_ap_hir::ModuleDef;
use ra_ap_syntax::{SourceFile, ast};
use whippy_evidence::{Answer, Reason, Span};

pub fn of(sema: &Sema<'_>, source: &SourceFile, span: Span) -> Result<Answer, Reason> {
    if let Some(assignment) = node::<ast::BinExpr>(source, span) {
        if !matches!(
            assignment.op_kind().ok_or(Reason::NoNode)?,
            ast::BinaryOp::Assignment { .. }
        ) {
            return Ok(Answer::Holds(false));
        }
        let left = assignment.lhs().ok_or(Reason::NoNode)?;
        if !is_guard_scalar_field(sema, &left)? {
            return Ok(Answer::Holds(false));
        }
        return Ok(Answer::Holds(true));
    }
    let field = node::<ast::FieldExpr>(source, span).ok_or(Reason::NoNode)?;
    Ok(Answer::Holds(is_guard_scalar_field(
        sema,
        &ast::Expr::FieldExpr(field),
    )?))
}

fn is_guard_scalar_field(sema: &Sema<'_>, expression: &ast::Expr) -> Result<bool, Reason> {
    let ast::Expr::FieldExpr(field) = expression else {
        return Ok(false);
    };
    let mut receiver = field.expr().ok_or(Reason::NoNode)?;
    while let ast::Expr::FieldExpr(nested) = receiver {
        receiver = nested.expr().ok_or(Reason::NoNode)?;
    }
    let ast::Expr::MethodCallExpr(unwrap) = &receiver else {
        return Ok(false);
    };
    if !unwrap.name_ref().is_some_and(|name| name.text() == "unwrap") {
        return Ok(false);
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
        return Ok(false);
    }
    let result = sema
        .type_of_expr(expression)
        .ok_or(Reason::UnknownType)?
        .original;
    if result.contains_unknown() {
        return Err(Reason::UnknownType);
    }
    Ok(result.is_bool()
        || result.is_int_or_uint()
        || result.as_builtin().is_some_and(|ty| ty.is_float()))
}
