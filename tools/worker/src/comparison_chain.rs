use crate::{answer::node, extraction::Sema};
use ra_ap_hir::{LangItem, Trait};
use ra_ap_syntax::{AstNode, SourceFile, SyntaxKind, SyntaxNode, ast};
use whippy_evidence::{Answer, Reason, Span};

pub fn of(sema: &Sema<'_>, source: &SourceFile, span: Span) -> Result<Answer, Reason> {
    let root = node::<ast::IfExpr>(source, span).ok_or(Reason::NoNode)?;
    if root
        .syntax()
        .descendants()
        .any(|child| ast::MacroCall::can_cast(child.kind()))
    {
        return Ok(Answer::Holds(false));
    }
    if in_const_context(root.syntax()) {
        return Ok(Answer::Holds(false));
    }

    let mut conditions = Vec::new();
    let mut current = root;
    loop {
        conditions.push(current.condition().ok_or(Reason::NoNode)?);
        match current.else_branch().ok_or(Reason::NoNode)? {
            ast::ElseBranch::IfExpr(next) => current = next,
            ast::ElseBranch::Block(_) => break,
        }
    }
    if conditions.len() < 2 {
        return Ok(Answer::Holds(false));
    }

    let mut first = None;
    for pair in conditions.windows(2) {
        let (ast::Expr::BinExpr(left), ast::Expr::BinExpr(right)) = (&pair[0], &pair[1]) else {
            return Ok(Answer::Holds(false));
        };
        let (Some(left_op), Some(right_op)) = (left.op_token(), right.op_token()) else {
            return Err(Reason::NoNode);
        };
        if !matches!(left_op.text(), "<" | ">" | "==")
            || !matches!(right_op.text(), "<" | ">" | "==")
        {
            return Ok(Answer::Holds(false));
        }
        let (left_a, left_b) = (left.lhs().ok_or(Reason::NoNode)?, left.rhs().ok_or(Reason::NoNode)?);
        let (right_a, right_b) = (right.lhs().ok_or(Reason::NoNode)?, right.rhs().ok_or(Reason::NoNode)?);
        let fixed = same_written(&left_a, &right_a) && same_written(&left_b, &right_b);
        let transposed = same_written(&left_a, &right_b) && same_written(&left_b, &right_a);
        if !fixed && !transposed {
            return Ok(Answer::Holds(false));
        }
        if left_op.text() == right_op.text() && (left_op.text() == "==" || !transposed) {
            return Ok(Answer::Holds(false));
        }
        first.get_or_insert((left_a, left_b));
    }

    let (left, _) = first.ok_or(Reason::NoNode)?;
    let ty = sema.type_of_expr(&left).ok_or(Reason::UnknownType)?.original;
    if ty.contains_unknown() {
        return Err(Reason::UnknownType);
    }
    let scope = sema.scope(root.syntax()).ok_or(Reason::Unresolved)?;
    let ord = Trait::lang(sema.db, scope.krate(), LangItem::Ord).ok_or(Reason::Unresolved)?;
    Ok(Answer::Holds(ty.impls_trait(sema.db, ord, &[])))
}

fn same_written(left: &ast::Expr, right: &ast::Expr) -> bool {
    fn tokens(node: &SyntaxNode) -> Vec<(SyntaxKind, String)> {
        node.descendants_with_tokens()
            .filter_map(ra_ap_syntax::NodeOrToken::into_token)
            .filter(|token| {
                !matches!(
                    token.kind(),
                    SyntaxKind::WHITESPACE
                )
            })
            .map(|token| (token.kind(), token.text().to_string()))
            .collect()
    }
    tokens(left.syntax()) == tokens(right.syntax())
}

fn in_const_context(node: &SyntaxNode) -> bool {
    node.ancestors().any(|ancestor| {
        ast::Const::can_cast(ancestor.kind())
            || ast::Static::can_cast(ancestor.kind())
            || ast::Fn::cast(ancestor.clone()).is_some_and(|function| {
                function.syntax().text().to_string().contains("const fn")
            })
    })
}
