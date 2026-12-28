//! A negated two-way decision can put the positive case first.
use ra_ap_syntax::{
    AstNode, TextRange, ast,
    ast::{BinaryOp, CmpOp, UnaryOp},
};
use whippy_candidate::Candidate;
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::if_not_else",
    groups: &["clippy::pedantic"],
    default: Level::Allow,
};

#[must_use]
pub fn check(branch: &ast::IfExpr) -> Option<Candidate> {
    let ast::ElseBranch::Block(_) = branch.else_branch()? else {
        return None;
    };
    if let Some(parent) = branch.syntax().parent().and_then(ast::IfExpr::cast)
        && matches!(parent.else_branch(), Some(ast::ElseBranch::IfExpr(alternative)) if alternative == *branch)
    {
        return None;
    }
    let condition = super::without_parens(branch.condition()?)?;
    let message = if matches!(&condition, ast::Expr::PrefixExpr(prefix) if prefix.op_kind() == Some(UnaryOp::Not))
    {
        "unnecessary boolean `not` operation"
    } else if matches!(condition, ast::Expr::BinExpr(binary) if binary.op_kind() == Some(BinaryOp::CmpOp(CmpOp::Eq { negated: true })))
    {
        "unnecessary `!=` operation"
    } else {
        return None;
    };
    Some(Candidate {
        lint: &LINT,
        range: TextRange::new(
            branch.if_token()?.text_range().start(),
            branch.syntax().text_range().end(),
        ),
        message,
    })
}

#[cfg(test)]
#[path = "tests/if_not_else.rs"]
mod tests;
