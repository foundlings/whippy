use crate::{answer::node, definition::builtin_path, extraction::Sema};
use ra_ap_hir::{ModuleDef, Type};
use ra_ap_syntax::{AstNode, SourceFile, ast};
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

    if expression
        .syntax()
        .parent()
        .and_then(ast::LetExpr::cast)
        .is_some()
    {
        return guard_option_condition(sema, &expression).map(Answer::Holds);
    }

    let mut receiver = match &expression {
        ast::Expr::FieldExpr(field) => field.expr(),
        ast::Expr::MethodCallExpr(call) => call.receiver(),
        ast::Expr::PrefixExpr(prefix) if prefix.op_kind() == Some(ast::UnaryOp::Deref) => {
            prefix.expr()
        },
        _ => return Ok(Answer::Holds(false)),
    }
    .ok_or(Reason::NoNode)?;
    let through_field = matches!(receiver, ast::Expr::FieldExpr(_));
    while let ast::Expr::FieldExpr(field) = receiver {
        receiver = field.expr().ok_or(Reason::NoNode)?;
    }
    match &receiver {
        ast::Expr::MethodCallExpr(call)
            if call.name_ref().is_some_and(|name| name.text() == "unwrap") => {},
        ast::Expr::CallExpr(_) if through_field => {},
        _ => return Ok(Answer::Holds(false)),
    }
    let guard = sema
        .type_of_expr(&receiver)
        .ok_or(Reason::UnknownType)?
        .original;
    if guard.contains_unknown() {
        return Err(Reason::UnknownType);
    }
    if !standard_guard(sema, &guard) {
        return Ok(Answer::Holds(false));
    }
    let result = sema
        .type_of_expr(&expression)
        .ok_or(Reason::UnknownType)?
        .original;
    if result.contains_unknown() {
        return Err(Reason::UnknownType);
    }
    Ok(Answer::Holds(scalar(&result)))
}

fn scalar(ty: &Type<'_>) -> bool {
    ty.is_bool() || ty.is_int_or_uint() || ty.as_builtin().is_some_and(|item| item.is_float())
}

fn standard_guard(sema: &Sema<'_>, ty: &Type<'_>) -> bool {
    ty.as_adt()
        .and_then(|adt| builtin_path(sema.db, ModuleDef::Adt(adt)))
        .is_some_and(|path| {
            matches!(
                path.as_str(),
                "sync::MutexGuard"
                    | "sync::RwLockReadGuard"
                    | "sync::RwLockWriteGuard"
                    | "sync::poison::mutex::MutexGuard"
                    | "sync::poison::rwlock::RwLockReadGuard"
                    | "sync::poison::rwlock::RwLockWriteGuard"
            )
        })
}

fn guard_option_condition(sema: &Sema<'_>, expression: &ast::Expr) -> Result<bool, Reason> {
    let ast::Expr::MethodCallExpr(call) = expression else {
        return Ok(false);
    };
    let name = call.name_ref().ok_or(Reason::NoNode)?;
    let receiver = call.receiver().ok_or(Reason::NoNode)?;
    let guard = match &*name.text() {
        "copied" => {
            let ast::Expr::MethodCallExpr(first) = receiver else {
                return Ok(false);
            };
            if !first
                .name_ref()
                .is_some_and(|method| method.text() == "first")
                || !builtin_method(sema, &first)?
            {
                return Ok(false);
            }
            first.receiver().ok_or(Reason::NoNode)?
        },
        "pop" => receiver,
        _ => return Ok(false),
    };
    if !matches!(&guard, ast::Expr::MethodCallExpr(unwrap) if unwrap.name_ref().is_some_and(|method| method.text()=="unwrap"))
        || !builtin_method(sema, call)?
    {
        return Ok(false);
    }
    let guard_type = sema
        .type_of_expr(&guard)
        .ok_or(Reason::UnknownType)?
        .original;
    if guard_type.contains_unknown() {
        return Err(Reason::UnknownType);
    }
    if !standard_guard(sema, &guard_type) {
        return Ok(false);
    }
    let Some(inner) = guard_type.type_arguments().next() else {
        return Ok(false);
    };
    let Some(vector) = inner.as_adt() else {
        return Ok(false);
    };
    if builtin_path(sema.db, ModuleDef::Adt(vector)).as_deref() != Some("vec::Vec") {
        return Ok(false);
    }
    let result = sema
        .type_of_expr(expression)
        .ok_or(Reason::UnknownType)?
        .original;
    if result.contains_unknown() {
        return Err(Reason::UnknownType);
    }
    Ok(result
        .as_adt()
        .and_then(|adt| builtin_path(sema.db, ModuleDef::Adt(adt)))
        .as_deref()
        == Some("option::Option")
        && result
            .type_arguments()
            .next()
            .is_some_and(|item| item.is_int_or_uint()))
}

fn builtin_method(sema: &Sema<'_>, call: &ast::MethodCallExpr) -> Result<bool, Reason> {
    let method = sema.resolve_method_call(call).ok_or(Reason::Unresolved)?;
    Ok(method.module(sema.db).krate(sema.db).is_builtin(sema.db))
}
