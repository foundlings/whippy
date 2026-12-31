//! Prove a written cast has a function path and a direct builtin integer target.
use ra_ap_hir::{ModuleDef, PathResolution, Semantics};
use ra_ap_ide_db::RootDatabase;
use ra_ap_syntax::{AstNode, SourceFile, ast};
use whippy_evidence::{Answer, Reason, Span};

use crate::answer::node;

type Sema<'db> = Semantics<'db, RootDatabase>;

pub fn of(sema: &Sema<'_>, source: &SourceFile, span: Span) -> Result<Answer, Reason> {
    let operand = node::<ast::Expr>(source, span).ok_or(Reason::NoNode)?;
    let cast = operand
        .syntax()
        .parent()
        .and_then(ast::CastExpr::cast)
        .ok_or(Reason::NoNode)?;
    if cast.expr().as_ref() != Some(&operand) {
        return Err(Reason::NoNode);
    }
    let ast::Expr::PathExpr(path_expression) = operand else {
        return Ok(Answer::Holds(false));
    };
    let path = path_expression.path().ok_or(Reason::NoNode)?;
    let resolution = sema.resolve_path(&path).ok_or(Reason::Unresolved)?;
    let source_type = sema
        .type_of_expr(&ast::Expr::PathExpr(path_expression))
        .ok_or(Reason::UnknownType)?
        .original;
    if source_type.contains_unknown() {
        return Err(Reason::UnknownType);
    }
    if !source_type.is_fn() {
        return Ok(Answer::Holds(false));
    }
    let direct_function_or_local = match resolution {
        PathResolution::Def(ModuleDef::Function(_)) => true,
        PathResolution::Local(local) => {
            let local_type = local.ty(sema.db);
            if local_type.contains_unknown() {
                return Err(Reason::UnknownType);
            }
            local_type.is_fn()
        },
        _ => false,
    };
    if !direct_function_or_local {
        return Ok(Answer::Holds(false));
    }
    let target = cast.ty().ok_or(Reason::NoNode)?;
    let ast::Type::PathType(target_path) = &target else {
        return Ok(Answer::Holds(false));
    };
    let target_resolution = sema
        .resolve_path(&target_path.path().ok_or(Reason::NoNode)?)
        .ok_or(Reason::Unresolved)?;
    let PathResolution::Def(ModuleDef::BuiltinType(primitive)) = target_resolution else {
        // A user-defined alias named like a primitive is not a builtin target.
        return Ok(Answer::Holds(false));
    };
    if !(primitive.is_int() || primitive.is_uint()) || primitive.name().as_str() == "usize" {
        return Ok(Answer::Holds(false));
    }
    let target_type = sema.resolve_type(&target).ok_or(Reason::UnknownType)?;
    if target_type.contains_unknown() {
        return Err(Reason::UnknownType);
    }
    if target_type.as_builtin() != Some(primitive) {
        return Err(Reason::Unresolved);
    }
    Ok(Answer::Holds(true))
}
