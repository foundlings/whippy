//! Prove a standard Cell occurs in the active constructor path of a constant.
use ra_ap_hir::{Adt, ModuleDef, PathResolution, StructKind};
use ra_ap_syntax::{AstNode, SourceFile, ast, ast::HasArgList};
use whippy_evidence::{Answer, Reason, Span};

use crate::{answer::node, definition::builtin_path, extraction::Sema};

pub(crate) fn of(
    sema: &Sema<'_>,
    source: &SourceFile,
    span: Span,
) -> Result<Answer, Reason> {
    let expression = node::<ast::Expr>(source, span).ok_or(Reason::NoNode)?;
    Ok(Answer::Holds(active(sema, expression, &mut 48)))
}

fn active(sema: &Sema<'_>, expression: ast::Expr, remaining: &mut u16) -> bool {
    let Some(next) = remaining.checked_sub(1) else {
        return false;
    };
    *remaining = next;
    if let ast::Expr::ParenExpr(paren) = expression {
        return paren
            .expr()
            .is_some_and(|inner| active(sema, inner, remaining));
    }
    if let ast::Expr::BlockExpr(block) = expression {
        return block
            .stmt_list()
            .and_then(|block| block.tail_expr())
            .is_some_and(|tail| active(sema, tail, remaining));
    }
    let ast::Expr::CallExpr(call) = expression else {
        return false;
    };
    let Some(ast::Expr::PathExpr(callee)) = call.expr() else {
        return false;
    };
    let Some(path) = callee.path() else {
        return false;
    };
    let Some(resolution) = sema.resolve_path(&path) else {
        return false;
    };
    if matches!(&resolution, PathResolution::Def(ModuleDef::Function(function))
        if builtin_path(sema.db, ModuleDef::Function(*function)).as_deref()
            == Some("cell::Cell::new"))
    {
        return true;
    }
    let Some(ty) = sema.type_of_expr(&ast::Expr::CallExpr(call.clone())) else {
        return false;
    };
    let Some(arguments) = call.arg_list() else {
        return false;
    };
    match resolution {
        PathResolution::Def(ModuleDef::EnumVariant(variant)) => {
            let Some(Adt::Enum(found)) = ty.original.as_adt() else {
                return false;
            };
            if variant.parent_enum(sema.db) != found {
                return false;
            }
            let mut values = arguments.args();
            let Some(value) = values.next() else {
                return false;
            };
            values.next().is_none() && active(sema, value, remaining)
        },
        PathResolution::Def(ModuleDef::Adt(adt @ Adt::Struct(struct_)))
            if ty.original.as_adt() == Some(adt)
                && struct_.kind(sema.db) == StructKind::Tuple =>
        {
            arguments
                .args()
                .any(|value| active(sema, value, remaining))
        },
        _ => false,
    }
}
