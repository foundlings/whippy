//! A key needed in both branches cannot move into entry before the branch.
use ra_ap_hir::Semantics;
use ra_ap_ide_db::RootDatabase;
use ra_ap_syntax::{AstNode, SourceFile, ast};
use whippy_evidence::{Answer, Reason, Span};

use crate::fallback_borrow::place_local;

pub fn reused(
    sema: &Semantics<'_, RootDatabase>,
    source: &SourceFile,
    span: Span,
) -> Result<Answer, Reason> {
    let key = crate::answer::node::<ast::Expr>(source, span).ok_or(Reason::NoNode)?;
    let ty = sema.type_of_expr(&key).ok_or(Reason::UnknownType)?.original;
    if ty.contains_unknown() {
        return Err(Reason::UnknownType);
    }
    if ty.is_copy(sema.db) {
        return Ok(Answer::Holds(false));
    }
    let branch = key
        .syntax()
        .ancestors()
        .find_map(ast::IfExpr::cast)
        .ok_or(Reason::NoNode)?;
    let local = place_local(sema, key).ok_or(Reason::Unresolved)?;
    let left = branch.then_branch().ok_or(Reason::NoNode)?;
    let right = branch.else_branch().ok_or(Reason::NoNode)?;
    for arm in [left.syntax(), right.syntax()] {
        if !arm
            .descendants()
            .filter_map(ast::PathExpr::cast)
            .any(|path| place_local(sema, ast::Expr::PathExpr(path)) == Some(local))
        {
            return Ok(Answer::Holds(false));
        }
    }
    Ok(Answer::Holds(true))
}
