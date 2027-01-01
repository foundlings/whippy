use crate::{answer::node, definition::builtin_path, extraction::Sema};
use ra_ap_hir::ModuleDef;
use ra_ap_syntax::{SourceFile, ast};
use whippy_evidence::{Answer, Reason, Span};

pub fn of(sema: &Sema<'_>, source: &SourceFile, span: Span) -> Result<Answer, Reason> {
    let pattern = node::<ast::IdentPat>(source, span).ok_or(Reason::NoNode)?;
    let Some(name) = pattern.name() else { return Ok(Answer::Holds(false)) };
    let Some(local) = pattern.syntax().ancestors().find_map(ast::LetStmt::cast) else { return Ok(Answer::Holds(false)) };
    let Some(ast::Expr::MethodCallExpr(unwrap)) = local.initializer() else { return Ok(Answer::Holds(false)) };
    if !unwrap.name_ref().is_some_and(|method| method.text() == "unwrap") { return Ok(Answer::Holds(false)); }
    let Some(ast::Expr::MethodCallExpr(lock)) = unwrap.receiver() else { return Ok(Answer::Holds(false)) };
    if !lock.name_ref().is_some_and(|method| method.text() == "lock") { return Ok(Answer::Holds(false)); }
    let guard = sema.type_of_expr(&ast::Expr::MethodCallExpr(unwrap)).ok_or(Reason::UnknownType)?.original;
    if guard.contains_unknown() { return Err(Reason::UnknownType); }
    let standard_guard = guard.as_adt().and_then(|adt| builtin_path(sema.db, ModuleDef::Adt(adt))).as_deref()
        == Some("sync::poison::mutex::MutexGuard");
    if !standard_guard { return Ok(Answer::Holds(false)); }
    let binding = name.text().to_string();
    let list = local.syntax().parent().and_then(ast::StmtList::cast).ok_or(Reason::NoNode)?;
    let mut used = false;
    for statement in list.statements() {
        if statement.syntax().text_range().start() <= local.syntax().text_range().start() { continue; }
        let text = statement.syntax().text().to_string();
        if text.contains(&binding) {
            used = true;
            if text.contains("&") || text.contains("ref ") || text.contains("drop(") { return Ok(Answer::Holds(false)); }
            let Some(expression) = statement.syntax().descendants().find_map(ast::MethodCallExpr::cast) else { continue };
            let expression = ast::Expr::MethodCallExpr(expression);
            let ty = sema.type_of_expr(&expression).ok_or(Reason::UnknownType)?.original;
            if ty.contains_unknown() { return Err(Reason::UnknownType); }
            return Ok(Answer::Holds(ty.is_unit() || ty.is_bool() || ty.is_int_or_uint() || ty.as_builtin().is_some_and(|builtin| builtin.is_float())));
        }
    }
    Ok(Answer::Holds(used))
}
