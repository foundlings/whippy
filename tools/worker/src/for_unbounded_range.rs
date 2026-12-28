//! Establish a primitive start and check explicit exits from a written range loop.
use crate::{
    answer::node,
    iterator_steps::{Sema, ungroup},
};
use ra_ap_hir::HasSource;
use ra_ap_syntax::{
    AstNode, SourceFile, SyntaxNode, WalkEvent,
    ast::{self, HasLoopBody, RangeItem},
};
use whippy_evidence::{Reason, Span};

fn loop_node(node: &SyntaxNode) -> bool {
    ast::LoopExpr::can_cast(node.kind())
        || ast::WhileExpr::can_cast(node.kind())
        || ast::ForExpr::can_cast(node.kind())
}

fn exits(sema: &Sema<'_>, node: &SyntaxNode, body: &SyntaxNode) -> bool {
    let mut walk = body.preorder();
    while let Some(event) = walk.next() {
        let WalkEvent::Enter(part) = event else {
            continue;
        };
        if ast::Item::can_cast(part.kind())
            || ast::ClosureExpr::can_cast(part.kind())
            || ast::BlockExpr::cast(part.clone())
                .is_some_and(|block| block.async_token().is_some() || block.gen_token().is_some())
        {
            walk.skip_subtree();
            continue;
        }
        if let Some(exit) = ast::BreakExpr::cast(part.clone()) {
            if let Some(label) = exit.lifetime() {
                if sema
                    .resolve_label(&label)
                    .and_then(|target| target.source(sema.db))
                    .is_none_or(|target| {
                        !body
                            .text_range()
                            .contains_range(target.value.syntax().text_range())
                    })
                {
                    return true;
                }
            } else if part.ancestors().skip(1).find(loop_node).as_ref() == Some(node) {
                return true;
            }
        } else if let Some(skip) = ast::ContinueExpr::cast(part.clone()) {
            if let Some(label) = skip.lifetime()
                && sema
                    .resolve_label(&label)
                    .and_then(|target| target.source(sema.db))
                    .is_none_or(|target| {
                        !node
                            .text_range()
                            .contains_range(target.value.syntax().text_range())
                    })
            {
                return true;
            }
        } else if ast::ReturnExpr::can_cast(part.kind())
            || ast::YieldExpr::can_cast(part.kind())
            || ast::TryExpr::can_cast(part.kind())
        {
            return true;
        } else if let Some(expression) = ast::Expr::cast(part)
            && matches!(
                expression,
                ast::Expr::CallExpr(_) | ast::Expr::MethodCallExpr(_) | ast::Expr::MacroExpr(_)
            )
            && sema
                .type_of_expr(&expression)
                .is_some_and(|info| info.original.is_never())
        {
            return true;
        }
    }
    false
}

pub fn of(sema: &Sema<'_>, source: &SourceFile, span: Span) -> Result<bool, Reason> {
    let expression = node::<ast::ForExpr>(source, span).ok_or(Reason::NoNode)?;
    let ast::Expr::RangeExpr(range) =
        ungroup(expression.iterable().ok_or(Reason::NoNode)?).ok_or(Reason::NoNode)?
    else {
        return Ok(false);
    };
    let start = range.start().ok_or(Reason::NoNode)?;
    let ty = sema
        .type_of_expr(&start)
        .ok_or(Reason::UnknownType)?
        .adjusted();
    if !ty.is_int_or_uint() && !ty.is_char() {
        return Ok(false);
    }
    let body = expression.loop_body().ok_or(Reason::NoNode)?;
    Ok(!exits(sema, expression.syntax(), body.syntax()))
}
