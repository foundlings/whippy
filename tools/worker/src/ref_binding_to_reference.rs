//! Prove that a written `ref` binding adds a shared reference to a shared reference.
use ra_ap_hir::Mutability;
use ra_ap_syntax::{ast::HasName, SyntaxKind, AstNode, SourceFile, ast};
use whippy_evidence::{Answer, Reason, Span};

use crate::{answer, extraction::Sema};

pub fn of(sema: &Sema<'_>, source: &SourceFile, span: Span) -> Result<Answer, Reason> {
    let binding = answer::node::<ast::IdentPat>(source, span).ok_or(Reason::NoNode)?;
    if binding.ref_token().is_none()
        || binding.mut_token().is_some()
        || binding.at_token().is_some()
    {
        return Ok(Answer::Holds(false));
    }
    let local = sema.to_def(&binding).ok_or(Reason::Unresolved)?;
    let Some((referent, Mutability::Shared)) = local.ty(sema.db).as_reference() else {
        return Ok(Answer::Holds(false));
    };
    if !matches!(referent.as_reference(), Some((_, Mutability::Shared))) {
        return Ok(Answer::Holds(false));
    }
    let owner = binding
        .syntax()
        .ancestors()
        .find(|n| {
            ast::MatchArm::can_cast(n.kind())
                || ast::ClosureExpr::can_cast(n.kind())
                || ast::Fn::can_cast(n.kind())
        })
        .ok_or(Reason::NoNode)?;
    let name = binding.name().ok_or(Reason::NoNode)?;
    let mut direct = false;
    for token in owner
        .descendants_with_tokens()
        .filter_map(|n| n.into_token())
        .filter(|t| {
            t.kind() == SyntaxKind::IDENT
                && t.text() == name.text()
                && t.text_range().start() >= binding.syntax().text_range().end()
        })
    {
        let in_macro = token
            .parent()
            .is_some_and(|parent| ast::TokenTree::can_cast(parent.kind()));
        let written = if in_macro {
            let mut expanded = sema.descend_into_macros(token).into_iter();
            let Some(first) = expanded.next() else {
                return Err(Reason::Unresolved);
            };
            if expanded.next().is_some() {
                return Ok(Answer::Holds(false));
            }
            first
        } else {
            token
        };
        let Some(path) = written.parent_ancestors().find_map(ast::PathExpr::cast) else {
            return Ok(Answer::Holds(false));
        };
        if crate::extraction::local(sema, ast::Expr::PathExpr(path.clone())) != Some(local) {
            return Ok(Answer::Holds(false));
        }
        let parent = path.syntax().parent().ok_or(Reason::NoNode)?;
        if in_macro {
            direct = true;
            continue;
        }
        if ast::PrefixExpr::cast(parent.clone())
            .is_some_and(|expr| expr.op_kind() == Some(ast::UnaryOp::Deref))
        {
            continue;
        }
        if !(ast::LetStmt::can_cast(parent.kind())
            || ast::MatchArm::can_cast(parent.kind())
            || ast::StmtList::can_cast(parent.kind())
            || ast::ReturnExpr::can_cast(parent.kind())
            || ast::ExprStmt::can_cast(parent.kind()))
        {
            return Ok(Answer::Holds(false));
        }
        direct = true;
    }
    Ok(Answer::Holds(direct))
}
