use ra_ap_syntax::{AstNode, SourceFile, ast};
use whippy_evidence::{Answer, Reason, Span};

use crate::extraction::{self, Sema, ungroup};

pub fn of(sema: &Sema<'_>, source: &SourceFile, span: Span) -> Result<Answer, Reason> {
    let borrow = crate::answer::node::<ast::RefExpr>(source, span).ok_or(Reason::NoNode)?;
    let ast::Expr::PrefixExpr(deref) = borrow.expr().and_then(ungroup).ok_or(Reason::NoNode)?
    else {
        return Ok(Answer::Holds(false));
    };
    let operand = deref.expr().and_then(ungroup).ok_or(Reason::NoNode)?;
    let parent = borrow
        .syntax()
        .ancestors()
        .skip(1)
        .find(|parent| !ast::ParenExpr::can_cast(parent.kind()))
        .ok_or(Reason::NoNode)?;
    let place = matches!(
        &operand,
        ast::Expr::PathExpr(_) | ast::Expr::FieldExpr(_) | ast::Expr::IndexExpr(_)
    );
    if matches!(operand, ast::Expr::MacroExpr(_))
        || matches!(&operand, ast::Expr::PrefixExpr(prefix) if prefix.op_kind() == Some(ast::UnaryOp::Deref))
        || ast::PrefixExpr::cast(parent.clone())
            .is_some_and(|prefix| prefix.op_kind() == Some(ast::UnaryOp::Deref))
        || place
            && ast::RefExpr::cast(parent.clone())
                .is_some_and(|reference| reference.mut_token().is_some())
        || place
            && ast::LetStmt::cast(parent.clone())
                .and_then(|binding| binding.pat())
                .is_some_and(|pat| {
                    pat.syntax()
                        .descendants()
                        .filter_map(ast::IdentPat::cast)
                        .any(|pattern| {
                            pattern.mut_token().is_some() && pattern.ref_token().is_some()
                        })
                })
    {
        return Ok(Answer::Holds(false));
    }
    if place
        && let Some(boundary) = parent.ancestors().find(|node| {
            ast::ClosureExpr::can_cast(node.kind())
                || ast::BlockExpr::cast(node.clone())
                    .is_some_and(|block| block.async_token().is_some())
        })
        && !extraction::local(sema, operand.clone()).is_some_and(|local| {
            local
                .primary_source(sema.db)
                .as_ident_pat()
                .is_some_and(|pat| {
                    pat.syntax().text_range().start() > boundary.text_range().start()
                })
        })
    {
        return Ok(Answer::Holds(false));
    }
    let input = sema
        .type_of_expr(&operand)
        .ok_or(Reason::UnknownType)?
        .original;
    let output = sema
        .type_of_expr(&ast::Expr::RefExpr(borrow))
        .ok_or(Reason::UnknownType)?;
    Ok(Answer::Holds(
        input.is_reference()
            && !input.is_mutable_reference()
            && !output.adjusted.is_some_and(|ty| ty.is_mutable_reference()),
    ))
}
