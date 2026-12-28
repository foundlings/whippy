//! Recognize opposite boolean outcomes that can be written as matches!.
use crate::{
    msrv,
    pattern_sites::{
        bool_literal, complete_arms, match_range, plain_block_value, tuple_field, unparenthesized,
    },
};
use ra_ap_syntax::{
    AstNode, SyntaxKind, SyntaxNode, TextRange,
    ast::{self, HasAttrs},
};
use whippy_candidate::Candidate;
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::match_like_matches_macro",
    groups: &["clippy::style", "clippy::all", "clippy::default"],
    default: Level::Warn,
};

pub struct BooleanBranches {
    pub candidate: Candidate,
    pub some_patterns: Vec<TextRange>,
}

impl BooleanBranches {
    #[must_use]
    pub fn lower(node: &SyntaxNode) -> Option<Self> {
        #[expect(
            clippy::wildcard_enum_match_arm,
            reason = "only written match and if expressions can match"
        )]
        let site = match node.kind() {
            SyntaxKind::MATCH_EXPR => match_site(&ast::MatchExpr::cast(node.clone())?),
            SyntaxKind::IF_EXPR => if_site(&ast::IfExpr::cast(node.clone())?),
            _ => return None,
        }?;
        if !msrv::supports_at(node, (1, 42))
            || node
                .descendants_with_tokens()
                .any(|token| token.kind() == SyntaxKind::COMMENT)
        {
            return None;
        }
        Some(site)
    }
}

fn if_site(branch: &ast::IfExpr) -> Option<BooleanBranches> {
    let ast::Expr::LetExpr(condition) = branch.condition()? else {
        return None;
    };
    let ast::ElseBranch::Block(otherwise) = branch.else_branch()? else {
        return None;
    };
    let positive = bool_literal(plain_block_value(ast::Expr::BlockExpr(
        branch.then_branch()?,
    ))?)?;
    let negative = bool_literal(plain_block_value(ast::Expr::BlockExpr(otherwise))?)?;
    if positive == negative {
        return None;
    }
    Some(BooleanBranches {
        candidate: Candidate {
            lint: &LINT,
            range: branch.syntax().text_range(),
            message: "`if let .. else` expression looks like `matches!` macro",
        },
        some_patterns: some_wildcard(condition.pat()?).into_iter().collect(),
    })
}

fn match_site(matching: &ast::MatchExpr) -> Option<BooleanBranches> {
    let arms: Vec<_> = complete_arms(matching)?.arms().collect();
    let (last, earlier) = arms.split_last()?;
    let first = earlier.first()?;
    if last.guard().is_some() || !matches!(unparenthesized(last.pat()?)?, ast::Pat::WildcardPat(_))
    {
        return None;
    }
    let positive = bool_literal(plain_block_value(first.expr()?)?)?;
    let negative = bool_literal(plain_block_value(last.expr()?)?)?;
    if positive == negative {
        return None;
    }
    let mut some_patterns = Vec::new();
    for arm in earlier {
        if arm.attrs().next().is_some()
            || arm.guard().is_some_and(|guard| {
                earlier.len() > 1 || guard.condition().is_some_and(contains_let_condition)
            })
            || bool_literal(plain_block_value(arm.expr()?)?)? != positive
        {
            return None;
        }
        some_patterns.extend(some_wildcard(arm.pat()?));
    }
    if last.attrs().next().is_some() {
        return None;
    }
    Some(BooleanBranches {
        candidate: Candidate {
            lint: &LINT,
            range: match_range(matching)?,
            message: "match expression looks like `matches!` macro",
        },
        some_patterns,
    })
}

fn contains_let_condition(condition: ast::Expr) -> bool {
    #[expect(
        clippy::wildcard_enum_match_arm,
        reason = "a nested if expression is not a let guard"
    )]
    match condition {
        ast::Expr::LetExpr(_) => true,
        ast::Expr::BinExpr(binary) => {
            binary.lhs().is_some_and(contains_let_condition)
                || binary.rhs().is_some_and(contains_let_condition)
        },
        ast::Expr::ParenExpr(paren) => paren.expr().is_some_and(contains_let_condition),
        _ => false,
    }
}

fn some_wildcard(pattern: ast::Pat) -> Option<TextRange> {
    let ast::Pat::TupleStructPat(tuple) = unparenthesized(pattern)? else {
        return None;
    };
    let path = tuple.path()?;
    let first = path
        .syntax()
        .descendants()
        .find_map(ast::PathSegment::cast)?;
    (first.name_ref()?.text() == "Some"
        && matches!(
            unparenthesized(tuple_field(&tuple)?)?,
            ast::Pat::WildcardPat(_)
        ))
    .then(|| tuple.syntax().text_range())
}

#[cfg(test)]
#[path = "tests/match_like_matches_macro.rs"]
mod tests;
