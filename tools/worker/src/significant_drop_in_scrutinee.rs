use crate::{answer::node, definition::builtin_path, extraction::Sema};
use ra_ap_hir::{ModuleDef, Type};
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

    if guard_option_condition(sema, &expression)? {
        return Ok(Answer::Holds(true));
    }

    let result = sema
        .type_of_expr(&expression)
        .ok_or(Reason::UnknownType)?
        .original;
    if result.contains_unknown() {
        return Err(Reason::UnknownType);
    }
    if !scalar(&result) {
        return Ok(Answer::Holds(false));
    }

    let guard_return = expression
        .syntax()
        .descendants()
        .filter_map(ast::Expr::cast)
        .any(|candidate| {
            matches!(candidate, ast::Expr::CallExpr(_) | ast::Expr::MethodCallExpr(_))
                && directly_contains(&expression, &candidate)
                && sema
                    .type_of_expr(&candidate)
                    .is_some_and(|ty| standard_guard(sema, &ty.original))
        });
    Ok(Answer::Holds(guard_return))
}

fn directly_contains(root: &ast::Expr, nested: &ast::Expr) -> bool {
    let mut current = nested.syntax().clone();
    while current != *root.syntax() {
        let Some(parent) = current.parent() else {
            return false;
        };
        if !matches!(
            parent.kind(),
            ra_ap_syntax::SyntaxKind::FIELD_EXPR
                | ra_ap_syntax::SyntaxKind::METHOD_CALL_EXPR
                | ra_ap_syntax::SyntaxKind::CALL_EXPR
                | ra_ap_syntax::SyntaxKind::PREFIX_EXPR
        ) {
            return false;
        }
        current = parent;
    }
    true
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
    let Some(call) = ast::MethodCallExpr::cast(expression.syntax().clone()) else {
        return Ok(false);
    };
    let Some(name) = call.name_ref().map(|name| name.text().to_string()) else {
        return Ok(false);
    };
    let Some(receiver) = call.receiver() else {
        return Ok(false);
    };
    let expected_receiver = match name.as_str() {
        "copied" => {
            let ast::Expr::MethodCallExpr(first) = &receiver else {
                return Ok(false);
            };
            if !first.name_ref().is_some_and(|method| method.text() == "first") {
                return Ok(false);
            }
            first.receiver().ok_or(Reason::NoNode)?
        },
        "pop" => receiver.clone(),
        _ => return Ok(false),
    };
    let Some(guard) = expected_receiver
        .syntax()
        .descendants()
        .filter_map(ast::Expr::cast)
        .find(|candidate| {
            matches!(candidate, ast::Expr::CallExpr(_) | ast::Expr::MethodCallExpr(_))
                && sema
                    .type_of_expr(candidate)
                    .is_some_and(|ty| standard_guard(sema, &ty.original))
        })
    else {
        return Ok(false);
    };
    let guard_type = sema
        .type_of_expr(&guard)
        .ok_or(Reason::UnknownType)?
        .original;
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
    let Some(option) = result.as_adt() else {
        return Ok(false);
    };
    if builtin_path(sema.db, ModuleDef::Adt(option)).as_deref() != Some("option::Option") {
        return Ok(false);
    }
    let Some(item) = result.type_arguments().next() else {
        return Ok(false);
    };
    if !item.is_int_or_uint() {
        return Ok(false);
    }
    let Some(parent) = expression.syntax().parent() else {
        return Ok(false);
    };
    let Some(let_expression) = ast::LetExpr::cast(parent) else {
        return Ok(false);
    };
    let Some(context) = let_expression.syntax().parent() else {
        return Ok(false);
    };
    Ok(ast::IfExpr::cast(context.clone()).is_some() || ast::WhileExpr::cast(context).is_some())
}
