//! Resolve pointer cast layouts and Clippy's unaligned-use exclusions.
use crate::{answer::node, definition::builtin_path};
use ra_ap_hir::{HirDisplay, Function, ModuleDef, PathResolution, Semantics};
use ra_ap_ide_db::RootDatabase;
use ra_ap_syntax::{AstNode, SourceFile, ast};
use ra_ap_syntax::ast::{HasArgList, HasGenericArgs};
use whippy_evidence::{Answer, Reason, Span};

type Semantic<'db> = Semantics<'db, RootDatabase>;

pub fn of(sema: &Semantic<'_>, source: &SourceFile, span: Span) -> Result<Answer, Reason> {
    let expression = node::<ast::Expr>(source, span).ok_or(Reason::NoNode)?;
    if unaligned_use(sema, &expression) {
        return Ok(Answer::Listed(None));
    }
    let (input_expression, output_expression) = match &expression {
        ast::Expr::CastExpr(cast) => {
            cast.ty().ok_or(Reason::NoNode)?;
            (cast.expr().ok_or(Reason::NoNode)?, expression.clone())
        },
        ast::Expr::MethodCallExpr(call)
            if call.name_ref().is_some_and(|name| name.text() == "cast") =>
        {
            let _target = call
                .generic_arg_list()
                .and_then(|arguments| arguments.generic_args().next())
                .and_then(|argument| match argument {
                    ast::GenericArg::TypeArg(argument) => argument.ty(),
                    _ => None,
                })
                .ok_or(Reason::NoNode)?;
            (call.receiver().ok_or(Reason::NoNode)?, expression.clone())
        },
        _ => return Err(Reason::NoNode),
    };
    let input = sema
        .type_of_expr(&input_expression)
        .ok_or(Reason::UnknownType)?
        .original;
    let output = sema
        .type_of_expr(&output_expression)
        .ok_or(Reason::UnknownType)?
        .original;
    let (Some(from), Some(to)) = (input.remove_raw_ptr(), output.remove_raw_ptr()) else {
        return Ok(Answer::Listed(None));
    };
    if from.contains_unknown() || to.contains_unknown() {
        return Err(Reason::UnknownType);
    }
    if is_c_void(sema, &from) {
        return Ok(Answer::Listed(None));
    }
    let from_layout = from.layout(sema.db).map_err(|_| Reason::UnknownLayout)?;
    let to_layout = to.layout(sema.db).map_err(|_| Reason::UnknownLayout)?;
    if from_layout.size() == 0 || from_layout.align() >= to_layout.align() {
        return Ok(Answer::Listed(None));
    }
    let target = sema
        .scope(expression.syntax())
        .ok_or(Reason::Unresolved)?
        .krate()
        .to_display_target(sema.db);
    let input = input.display(sema.db, target);
    let output = output.display(sema.db, target);
    Ok(Answer::Listed(Some(format!(
        "casting from `{input}` to a more-strictly-aligned pointer (`{output}`) ({} < {} bytes)",
        from_layout.align(),
        to_layout.align(),
    ))))
}

fn is_c_void(sema: &Semantic<'_>, ty: &ra_ap_hir::Type<'_>) -> bool {
    ty.as_adt().is_some_and(|adt| {
        builtin_path(sema.db, ModuleDef::Adt(adt)).as_deref() == Some("ffi::c_void")
    })
}

fn unaligned_use(sema: &Semantic<'_>, expression: &ast::Expr) -> bool {
    let mut outer = expression.syntax().clone();
    while let Some(parent) = outer.parent().and_then(ast::ParenExpr::cast) {
        outer = parent.syntax().clone();
    }
    let Some(parent) = outer.parent() else {
        return false;
    };
    let enclosing = if ast::ArgList::can_cast(parent.kind()) {
        parent.parent()
    } else {
        Some(parent)
    };
    let Some(parent) = enclosing.and_then(ast::Expr::cast) else {
        return false;
    };
    match parent {
        ast::Expr::MethodCallExpr(call)
            if call
                .receiver()
                .is_some_and(|receiver| receiver.syntax() == &outer) =>
        {
            sema.resolve_method_call(&call).is_some_and(|function| {
                function.module(sema.db).krate(sema.db).is_builtin(sema.db)
                    && matches!(
                        function.name(sema.db).as_str(),
                        "read_unaligned" | "write_unaligned"
                    )
            })
        },
        ast::Expr::CallExpr(call) => {
            let Some(first) = call
                .arg_list()
                .and_then(|arguments| arguments.args().next())
            else {
                return false;
            };
            if first.syntax() != &outer {
                return false;
            }
            let Some(ast::Expr::PathExpr(path_expression)) = call.expr() else {
                return false;
            };
            path_expression
                .path()
                .and_then(|path| sema.resolve_path(&path))
                .is_some_and(|resolution| {
                    matches!(resolution,
                    PathResolution::Def(ModuleDef::Function(function))
                        if is_builtin_unaligned(sema, function))
                })
        },
        _ => false,
    }
}

fn is_builtin_unaligned(sema: &Semantic<'_>, function: Function) -> bool {
    matches!(
        builtin_path(sema.db, ModuleDef::Function(function)).as_deref(),
        Some(
            "ptr::read_unaligned"
                | "ptr::write_unaligned"
                | "intrinsics::unaligned_volatile_load"
                | "intrinsics::unaligned_volatile_store"
        )
    )
}
