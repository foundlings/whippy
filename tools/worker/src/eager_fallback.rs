use crate::{answer::node, extraction::Sema};
use ra_ap_hir::{ModuleDef, PathResolution};
use ra_ap_syntax::{AstNode, SourceFile, ast};
use whippy_evidence::{Answer, Definition, Origin, Owner, Reason, Span};

pub fn of(sema: &Sema<'_>, source: &SourceFile, span: Span) -> Result<Answer, Reason> {
    let expression = node::<ast::Expr>(source, span).ok_or(Reason::NoNode)?;
    if expression.syntax().descendants().any(|child| {
        ast::ReturnExpr::can_cast(child.kind())
            || ast::BreakExpr::can_cast(child.kind())
            || ast::ContinueExpr::can_cast(child.kind())
            || ast::TryExpr::can_cast(child.kind())
    }) {
        return Ok(Answer::Holds(false));
    }
    expensive_call(sema, &expression).map(Answer::Holds)
}

fn expensive_call(sema: &Sema<'_>, expression: &ast::Expr) -> Result<bool, Reason> {
    for (index, child) in expression.syntax().descendants().enumerate() {
        if index >= 512 {
            return Err(Reason::Unresolved);
        }
        if let Some(call) = ast::CallExpr::cast(child.clone()) {
            let Some(ast::Expr::PathExpr(callee)) = call.expr() else {
                return Err(Reason::Unresolved);
            };
            match callee.path().and_then(|path| sema.resolve_path(&path)) {
                Some(PathResolution::Def(ModuleDef::Function(function))) => {
                    // Rust 1.100 exposes Vec allocation as const only under const_heap.
                    if !function.is_const(sema.db)
                        || matches!(
                            crate::definition::function_definition(sema.db, function),
                            Definition::Method {
                                owner: Owner::Inherent { origin: Origin::Builtin, path }, name
                            } if path == "vec::Vec" && name == "with_capacity"
                        )
                    {
                        return Ok(true);
                    }
                },
                Some(PathResolution::Local(_)) => {
                    let callee = ast::Expr::PathExpr(callee);
                    sema.resolve_expr_as_callable(&callee)
                        .ok_or(Reason::Unresolved)?;
                    return Ok(true);
                },
                Some(PathResolution::Def(ModuleDef::Adt(_) | ModuleDef::EnumVariant(_))) => {},
                _ => return Err(Reason::Unresolved),
            }
        } else if let Some(call) = ast::MethodCallExpr::cast(child) {
            let function = sema.resolve_method_call(&call).ok_or(Reason::Unresolved)?;
            if !function.is_const(sema.db) {
                return Ok(true);
            }
        }
    }
    Ok(false)
}
