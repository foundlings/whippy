//! Resolve direct function item casts to primitive integer targets.
use ra_ap_hir::{CallableKind, ModuleDef, PathResolution, Semantics};
use ra_ap_ide_db::RootDatabase;
use ra_ap_syntax::{AstNode, SourceFile, ast};
use whippy_evidence::{Answer, Reason, Span};

use crate::answer::node;

type Sema<'db> = Semantics<'db, RootDatabase>;

pub fn of(sema: &Sema<'_>, source: &SourceFile, span: Span) -> Result<Answer, Reason> {
    let operand = node::<ast::Expr>(source, span).ok_or(Reason::NoNode)?;
    let ast::Expr::PathExpr(path_expression) = &operand else {
        return Ok(Answer::Holds(false));
    };
    let cast = operand
        .syntax()
        .parent()
        .and_then(ast::CastExpr::cast)
        .ok_or(Reason::NoNode)?;
    if cast
        .expr()
        .is_none_or(|written| written.syntax().text_range() != operand.syntax().text_range())
    {
        return Err(Reason::NoNode);
    }
    let resolution = sema
        .resolve_path(&path_expression.path().ok_or(Reason::NoNode)?)
        .ok_or(Reason::Unresolved)?;
    let function_item = match resolution {
        PathResolution::Def(ModuleDef::Function(_)) => true,
        PathResolution::Local(local) => {
            let local_type = local.ty(sema.db);
            if local_type.contains_unknown() {
                return Err(Reason::UnknownType);
            }
            local_type.is_fn()
                && local_type
                    .as_callable(sema.db)
                    .is_some_and(|callable| matches!(callable.kind(), CallableKind::Function(_)))
        },
        _ => false,
    };
    if !function_item {
        return Ok(Answer::Holds(false));
    }
    let target = cast.ty().ok_or(Reason::NoNode)?;
    let ast::Type::PathType(target_path) = &target else {
        return Ok(Answer::Holds(false));
    };
    let resolution = sema
        .resolve_path(&target_path.path().ok_or(Reason::NoNode)?)
        .ok_or(Reason::Unresolved)?;
    let PathResolution::Def(ModuleDef::BuiltinType(primitive)) = resolution else {
        return Ok(Answer::Holds(false));
    };
    let is_integer = primitive.is_int() || primitive.is_uint();
    Ok(Answer::Holds(is_integer))
}
