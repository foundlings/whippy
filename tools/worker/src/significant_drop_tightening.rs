use crate::{answer::node, definition::builtin_path, extraction::Sema};
use ra_ap_hir::ModuleDef;
use ra_ap_syntax::{SourceFile, ast, AstNode, ast::HasName};
use whippy_evidence::{Answer, Reason, Span};

pub fn of(sema: &Sema<'_>, source: &SourceFile, span: Span) -> Result<Answer, Reason> {
    let pattern = node::<ast::IdentPat>(source, span).ok_or(Reason::NoNode)?;
    let Some(name) = pattern.name() else {
        return Ok(Answer::Holds(false));
    };
    let Some(local) = pattern.syntax().ancestors().find_map(ast::LetStmt::cast) else {
        return Ok(Answer::Holds(false));
    };
    let Some(ast::Expr::MethodCallExpr(unwrap)) = local.initializer() else {
        return Ok(Answer::Holds(false));
    };
    if !unwrap
        .name_ref()
        .is_some_and(|method| method.text() == "unwrap")
    {
        return Ok(Answer::Holds(false));
    }
    let Some(ast::Expr::MethodCallExpr(lock)) = unwrap.receiver() else {
        return Ok(Answer::Holds(false));
    };
    if !lock
        .name_ref()
        .is_some_and(|method| method.text() == "lock")
    {
        return Ok(Answer::Holds(false));
    }
    let guard = sema
        .type_of_expr(&ast::Expr::MethodCallExpr(unwrap))
        .ok_or(Reason::UnknownType)?
        .original;
    if guard.contains_unknown() {
        return Err(Reason::UnknownType);
    }
    let standard_guard = guard
        .as_adt()
        .and_then(|adt| builtin_path(sema.db, ModuleDef::Adt(adt)))
        .as_deref()
        == Some("sync::poison::mutex::MutexGuard");
    if !standard_guard {
        return Ok(Answer::Holds(false));
    }
    let binding = name.text().to_string();
    let list = local
        .syntax()
        .parent()
        .and_then(ast::StmtList::cast)
        .ok_or(Reason::NoNode)?;
    let mut used = false;
    for statement in list
        .statements()
        .skip_while(|stmt| stmt.syntax() != local.syntax())
        .skip(1)
    {
        let expr = match statement {
            ast::Stmt::LetStmt(stmt) => stmt.initializer(),
            ast::Stmt::ExprStmt(stmt) => stmt.expr(),
            _ => None,
        }
        .ok_or(Reason::NoNode)?;
        let receiver = match &expr {
            ast::Expr::MethodCallExpr(method) => method.receiver(),
            ast::Expr::PrefixExpr(prefix) => prefix.expr(),
            ast::Expr::CallExpr(_) => continue,
            _ => return Ok(Answer::Holds(false)),
        }
        .ok_or(Reason::NoNode)?;
        if receiver.syntax().text() != binding.as_str() {
            return Ok(Answer::Holds(false));
        }
        let ty = sema
            .type_of_expr(&expr)
            .ok_or(Reason::UnknownType)?
            .original;
        if ty.contains_unknown() {
            return Err(Reason::UnknownType);
        }
        if !(ty.is_unit() || ty.is_bool() || ty.is_int_or_uint() || ty.is_float() || ty.is_char()) {
            return Ok(Answer::Holds(false));
        }
        used = true;
    }
    Ok(Answer::Holds(used))
}
