//! Written match sites shared by the pattern checks.
use ra_ap_syntax::{
    AstNode, SyntaxNode, TextRange,
    ast::{self, HasAttrs},
};

pub(crate) fn unparenthesized(mut pattern: ast::Pat) -> Option<ast::Pat> {
    while let ast::Pat::ParenPat(paren) = pattern {
        pattern = paren.pat()?;
    }
    Some(pattern)
}

pub(crate) fn complete_arms(matching: &ast::MatchExpr) -> Option<ast::MatchArmList> {
    let arms = matching.match_arm_list()?;
    arms.r_curly_token()?;
    Some(arms)
}

pub(crate) fn sole_arm(matching: &ast::MatchExpr) -> Option<ast::MatchArm> {
    let mut arms = complete_arms(matching)?.arms();
    let arm = arms.next()?;
    if arms.next().is_some() || arm.guard().is_some() || conditional(&arm) {
        return None;
    }
    arm.expr()?;
    Some(arm)
}

pub(crate) fn conditional(node: &impl HasAttrs) -> bool {
    node.attrs()
        .any(|attr| matches!(attr.simple_name().as_deref(), Some("cfg" | "cfg_attr")))
}

pub(crate) fn initializer_owner(node: &SyntaxNode) -> Option<ast::LetStmt> {
    node.ancestors()
        .skip(1)
        .find(|parent| !ast::ParenExpr::can_cast(parent.kind()))
        .and_then(ast::LetStmt::cast)
}

pub(crate) fn local_range(local: &ast::LetStmt) -> Option<TextRange> {
    Some(TextRange::new(
        local.let_token()?.text_range().start(),
        local.syntax().text_range().end(),
    ))
}

pub(crate) fn match_range(matching: &ast::MatchExpr) -> Option<TextRange> {
    Some(TextRange::new(
        matching.match_token()?.text_range().start(),
        matching.syntax().text_range().end(),
    ))
}

/// Remove plain grouping blocks without losing any executed statements.
pub(crate) fn peel_body(mut expr: ast::Expr, allow_statement: bool) -> Option<ast::Expr> {
    loop {
        #[expect(
            clippy::wildcard_enum_match_arm,
            reason = "only plain grouping expressions can be removed"
        )]
        match expr {
            ast::Expr::ParenExpr(paren) => expr = paren.expr()?,
            ast::Expr::BlockExpr(block) if block.modifier().is_none() => {
                let body = block.stmt_list()?;
                let mut statements = body.statements();
                expr = match (body.tail_expr(), statements.next()) {
                    (Some(tail), None) => tail,
                    (None, Some(ast::Stmt::ExprStmt(statement)))
                        if allow_statement && statements.next().is_none() =>
                    {
                        statement.expr()?
                    },
                    _ => return Some(ast::Expr::BlockExpr(block)),
                };
            },
            _ => return Some(expr),
        }
    }
}

pub(crate) fn span(range: TextRange) -> whippy_evidence::Span {
    whippy_evidence::Span {
        start: range.start().into(),
        end: range.end().into(),
    }
}

pub(crate) fn ask(node: &impl AstNode, want: whippy_evidence::Want) -> whippy_evidence::Ask {
    whippy_evidence::Ask {
        span: span(node.syntax().text_range()),
        want,
    }
}

pub(crate) fn holds(facts: &whippy_evidence::Facts, ask: whippy_evidence::Ask) -> bool {
    matches!(
        facts.answer(ask.span, ask.want),
        Some(whippy_evidence::Answer::Holds(true))
    )
}

pub(crate) fn tuple_field(tuple: &ast::TupleStructPat) -> Option<ast::Pat> {
    let mut fields = tuple.fields();
    let field = fields.next()?;
    fields.next().is_none().then_some(field)
}

pub(crate) fn path_name(path: &ast::Path) -> Option<String> {
    Some(path.segment()?.name_ref()?.text().to_string())
}

pub(crate) fn variant_pattern_name(pattern: &ast::Pat) -> Option<String> {
    use ast::HasName;
    #[expect(
        clippy::wildcard_enum_match_arm,
        reason = "only directly written constructor names are needed"
    )]
    match pattern {
        ast::Pat::TupleStructPat(tuple) => path_name(&tuple.path()?),
        ast::Pat::PathPat(path) => path_name(&path.path()?),
        ast::Pat::IdentPat(binding) if binding.pat().is_none() => {
            Some(binding.name()?.text().to_string())
        },
        _ => None,
    }
}

pub(crate) fn bool_literal(expr: ast::Expr) -> Option<bool> {
    let ast::Expr::Literal(literal) = crate::tail_position::unparenthesized(expr)? else {
        return None;
    };
    if let ast::LiteralKind::Bool(value) = literal.kind() {
        Some(value)
    } else {
        None
    }
}

pub(crate) fn plain_block_value(expr: ast::Expr) -> Option<ast::Expr> {
    let expr = crate::tail_position::unparenthesized(expr)?;
    if let ast::Expr::BlockExpr(block) = expr {
        if block.label().is_some()
            || block.async_token().is_some()
            || block.gen_token().is_some()
            || block.try_block_modifier().is_some()
        {
            return None;
        }
        let list = block.stmt_list()?;
        if list.statements().next().is_some() {
            return None;
        }
        list.tail_expr()
    } else {
        Some(expr)
    }
}
