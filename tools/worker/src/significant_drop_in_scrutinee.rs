use crate::{answer::node, definition::builtin_path, extraction::Sema};
use ra_ap_hir::ModuleDef;
use ra_ap_syntax::{SourceFile, ast};
use whippy_evidence::{Answer, Reason, Span};

pub fn of(sema: &Sema<'_>, source: &SourceFile, span: Span) -> Result<Answer, Reason> {
    let call = node::<ast::MethodCallExpr>(source, span).ok_or(Reason::NoNode)?;
    let Some(name) = call.name_ref() else {
        return Ok(Answer::Holds(false));
    };
    if !matches!(name.text(), "is_empty" | "len" | "is_some" | "is_ok" | "contains") {
        return Ok(Answer::Holds(false));
    }
    let Some(receiver) = call.receiver() else {
        return Ok(Answer::Holds(false));
    };
    let unwrapped = receiver.syntax().descendants()
        .filter_map(ast::MethodCallExpr::cast)
        .find(|method| method.name_ref().is_some_and(|name| name.text() == "unwrap"));
    let Some(unwrapped) = unwrapped else {
        return Ok(Answer::Holds(false));
    };
    let Some(lock) = unwrapped.receiver().and_then(|receiver| ast::MethodCallExpr::cast(receiver.syntax().clone())) else {
        return Ok(Answer::Holds(false));
    };
    if !lock.name_ref().is_some_and(|name| matches!(name.text(), "lock" | "read" | "write")) {
        return Ok(Answer::Holds(false));
    }
    let lock_type = sema.type_of_expr(&ast::Expr::MethodCallExpr(unwrapped)).ok_or(Reason::UnknownType)?;
    let Some(adt) = lock_type.adjusted().as_adt() else {
        return Ok(Answer::Holds(false));
    };
    let guard = matches!(builtin_path(sema.db, ModuleDef::Adt(adt)).as_deref(),
        Some("sync::MutexGuard" | "sync::RwLockReadGuard" | "sync::RwLockWriteGuard"));
    let result_type = sema.type_of_expr(&ast::Expr::MethodCallExpr(call)).ok_or(Reason::UnknownType)?;
    let scalar = result_type.adjusted().is_bool()
        || result_type.adjusted().as_builtin().is_some_and(|kind| kind.is_int() || kind.is_uint() || kind.is_float());
    Ok(Answer::Holds(guard && scalar))
}
