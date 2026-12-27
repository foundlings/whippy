//! Shared reference coercions in inferred match initializers.
use ra_ap_hir::Semantics;
use ra_ap_ide_db::RootDatabase;
use ra_ap_syntax::{AstNode, ast};
use whippy_evidence::{Answer, Reason};

fn arm_for(argument: &ast::Expr) -> Option<ast::MatchArm> {
    let mut value = argument.syntax().clone();
    if let Some(exit) = ast::BreakExpr::cast(value.parent()?) {
        if exit.lifetime().is_some() {
            return None;
        }
        let body = exit.syntax().ancestors().find(|node| {
            ast::LoopExpr::can_cast(node.kind())
                || ast::ForExpr::can_cast(node.kind())
                || ast::WhileExpr::can_cast(node.kind())
                || ast::ClosureExpr::can_cast(node.kind())
                || ast::Fn::can_cast(node.kind())
        })?;
        let loop_expr = ast::LoopExpr::cast(body)?;
        if loop_expr
            .syntax()
            .descendants()
            .filter_map(ast::BreakExpr::cast)
            .take(2)
            .count()
            != 1
        {
            return None;
        }
        value = loop_expr.syntax().clone();
    }
    if let Some(list) = ast::StmtList::cast(value.parent()?) {
        let block = ast::BlockExpr::cast(list.syntax().parent()?)?;
        if block.tail_expr()?.syntax() != &value
            || block.label().is_some()
            || block.async_token().is_some()
            || block.try_block_modifier().is_some()
            || block.const_token().is_some()
            || block.gen_token().is_some()
        {
            return None;
        }
        value = block.syntax().clone();
    }
    ast::MatchArm::cast(value.parent()?)
}

// None delegates typed arms to the ordinary reference expectation check.
pub fn inferred(
    sema: &Semantics<'_, RootDatabase>,
    argument: &ast::Expr,
    borrow: &ast::RefExpr,
) -> Result<Option<Answer>, Reason> {
    let Some(arm) = arm_for(argument) else {
        return Ok(Some(Answer::Holds(false)));
    };
    let list = arm
        .syntax()
        .parent()
        .and_then(ast::MatchArmList::cast)
        .ok_or(Reason::NoNode)?;
    let matched = list
        .syntax()
        .parent()
        .and_then(ast::MatchExpr::cast)
        .ok_or(Reason::NoNode)?;
    let inferred = matched
        .syntax()
        .parent()
        .and_then(ast::LetStmt::cast)
        .is_some_and(|binding| binding.ty().is_none());
    if !inferred {
        return Ok(
            if argument
                .syntax()
                .parent()
                .is_some_and(|node| ast::MatchArm::can_cast(node.kind()))
            {
                None
            } else {
                Some(Answer::Holds(false))
            },
        );
    }
    let inner = borrow.expr().ok_or(Reason::NoNode)?;
    let ty = sema
        .type_of_expr(&inner)
        .ok_or(Reason::UnknownType)?
        .original;
    if !ty.is_reference()
        || ty.is_mutable_reference()
        || ty.contains_unknown()
        || sema
            .type_of_expr(&ast::Expr::MatchExpr(matched))
            .ok_or(Reason::UnknownType)?
            .original
            != ty
    {
        return Ok(Some(Answer::Holds(false)));
    }
    // Require an independent arm of precisely the resulting shared type.
    let independent = list.arms().filter(|other| other != &arm).any(|other| {
        other
            .expr()
            .and_then(|expr| sema.type_of_expr(&expr))
            .is_some_and(|info| info.original == ty && !info.has_adjustment())
    });
    Ok(Some(Answer::Holds(independent)))
}
