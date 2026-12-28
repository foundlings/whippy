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
