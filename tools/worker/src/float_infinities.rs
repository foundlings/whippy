//! Check the repeated binding and the owners of both qualified constants.
use ra_ap_hir::{Local, ModuleDef, PathResolution, Semantics};
use ra_ap_ide_db::RootDatabase;
use ra_ap_syntax::{SourceFile, ast};
use whippy_evidence::{Answer, Reason, Span};

use crate::{answer::node, epsilon::float_owner};

pub fn of(
    sema: &Semantics<'_, RootDatabase>,
    source: &SourceFile,
    span: Span,
) -> Result<Answer, Reason> {
    let outer = node::<ast::BinExpr>(source, span).ok_or(Reason::NoNode)?;
    let first = operand(sema, outer.lhs().ok_or(Reason::NoNode)?)?;
    let second = operand(sema, outer.rhs().ok_or(Reason::NoNode)?)?;
    Ok(Answer::Holds(first.is_some() && first == second))
}

fn operand<'db>(
    sema: &Semantics<'db, RootDatabase>,
    test: ast::Expr,
) -> Result<Option<Local<'db>>, Reason> {
    let ast::Expr::BinExpr(test) = test else {
        return Err(Reason::NoNode);
    };
    let (Some(ast::Expr::PathExpr(a)), Some(ast::Expr::PathExpr(b))) = (test.lhs(), test.rhs())
    else {
        return Err(Reason::NoNode);
    };
    let resolve = |expression: &ast::PathExpr| sema.resolve_path(&expression.path()?);
    let (local, expression, constant) = match (resolve(&a), resolve(&b)) {
        (Some(PathResolution::Local(local)), Some(PathResolution::Def(ModuleDef::Const(c)))) => {
            (local, a, c)
        },
        (Some(PathResolution::Def(ModuleDef::Const(c))), Some(PathResolution::Local(local))) => {
            (local, b, c)
        },
        (None, _) | (_, None) => return Err(Reason::Unresolved),
        _ => return Ok(None),
    };
    let Some(owner) = float_owner(sema, constant) else {
        return Ok(None);
    };
    let ty = sema
        .type_of_expr(&ast::Expr::PathExpr(expression))
        .ok_or(Reason::UnknownType)?
        .original;
    if ty.contains_unknown() {
        return Err(Reason::UnknownType);
    }
    Ok((ty.as_builtin() == Some(owner)).then_some(local))
}
