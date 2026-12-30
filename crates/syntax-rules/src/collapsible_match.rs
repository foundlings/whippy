//! Nested matches or if-let branches whose fallback belongs to the outer pattern.
use crate::{if_same_then_else::same_tokens, pattern_sites};
use ra_ap_syntax::{AstNode, SyntaxNode, ast, ast::HasName};
use whippy_candidate::Candidate;
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::collapsible_match",
    groups: &["clippy::all", "clippy::default", "clippy::style"],
    default: Level::Warn,
};

#[path = "collapsible_match_guard.rs"]
mod guard;
pub use guard::{GuardEdit, guard};

enum BranchKind {
    Match,
    IfLet,
}

struct Branch {
    pattern: ast::Pat,
    body: ast::Expr,
    fallback: Option<ast::Expr>,
    kind: BranchKind,
}

fn if_let(branch: &ast::IfExpr) -> Option<(ast::Expr, Branch)> {
    let ast::Expr::LetExpr(condition) = branch.condition()? else {
        return None;
    };
    let fallback = branch.else_branch().map(|branch| match branch {
        ast::ElseBranch::Block(block) => ast::Expr::BlockExpr(block),
        ast::ElseBranch::IfExpr(other) => ast::Expr::IfExpr(other),
    });
    Some((
        condition.expr()?,
        Branch {
            pattern: condition.pat()?,
            body: ast::Expr::BlockExpr(branch.then_branch()?),
            fallback,
            kind: BranchKind::IfLet,
        },
    ))
}

fn match_branch(matching: &ast::MatchExpr) -> Option<Branch> {
    let mut arms = pattern_sites::complete_arms(matching)?.arms();
    let first = arms.next()?;
    let second = arms.next()?;
    if arms.next().is_some()
        || [&first, &second]
            .into_iter()
            .any(|arm| arm.guard().is_some() || pattern_sites::conditional(arm))
    {
        return None;
    }
    let fallback = pattern_sites::unparenthesized(second.pat()?)?;
    if !matches!(fallback, ast::Pat::WildcardPat(_)) {
        return None;
    }
    Some(Branch {
        pattern: first.pat()?,
        body: first.expr()?,
        fallback: Some(second.expr()?),
        kind: BranchKind::Match,
    })
}

fn plain_name(expr: ast::Expr) -> Option<ast::NameRef> {
    let ast::Expr::PathExpr(expr) = expr else {
        return None;
    };
    let path = expr.path()?;
    if path.qualifier().is_some() || path.coloncolon_token().is_some() {
        return None;
    }
    path.segment()?.name_ref()
}

fn unit(expr: Option<&ast::Expr>) -> bool {
    match expr {
        None => true,
        Some(ast::Expr::BlockExpr(block)) if block.modifier().is_none() => block
            .stmt_list()
            .is_some_and(|body| body.statements().next().is_none() && body.tail_expr().is_none()),
        Some(ast::Expr::TupleExpr(tuple)) => tuple.fields().next().is_none(),
        Some(_) => false,
    }
}

fn mentions(expr: &ast::Expr, name: &ast::NameRef) -> bool {
    let name = name.text();
    expr.syntax().descendants().any(|node| {
        ast::NameRef::cast(node.clone()).is_some_and(|used| used.text() == name)
            || (ast::MacroCall::can_cast(node.kind())
                && node
                    .text()
                    .to_string()
                    .split(|c: char| !c.is_alphanumeric() && c != '_')
                    .any(|word| word == name))
    })
}

#[must_use]
pub fn check(node: &SyntaxNode) -> Option<Candidate> {
    let outer = if let Some(matching) = ast::MatchExpr::cast(node.clone()) {
        match_branch(&matching)?
    } else {
        if_let(&ast::IfExpr::cast(node.clone())?)?.1
    };
    let expr = pattern_sites::peel_body(outer.body, true)?;
    let end = expr.syntax().text_range().end();
    #[expect(
        clippy::wildcard_enum_match_arm,
        reason = "only written matches and if-let expressions have collapsible patterns"
    )]
    let (start, subject, inner) = match expr {
        ast::Expr::MatchExpr(matching) => (
            matching.match_token()?.text_range().start(),
            matching.expr()?,
            match_branch(&matching)?,
        ),
        ast::Expr::IfExpr(branch) => {
            let (subject, inner) = if_let(&branch)?;
            (branch.if_token()?.text_range().start(), subject, inner)
        },
        _ => return None,
    };
    let name = plain_name(pattern_sites::peel_body(subject, false)?)?;
    if outer
        .pattern
        .syntax()
        .descendants()
        .any(|node| ast::OrPat::can_cast(node.kind()))
        || !outer
            .pattern
            .syntax()
            .descendants()
            .filter_map(ast::IdentPat::cast)
            .any(|binding| {
                binding
                    .name()
                    .is_some_and(|binding_name| binding_name.text() == name.text())
            })
        || matches!(
            pattern_sites::unparenthesized(inner.pattern)?,
            ast::Pat::OrPat(_)
        )
        || mentions(&inner.body, &name)
        || inner
            .fallback
            .as_ref()
            .is_some_and(|fallback| mentions(fallback, &name))
    {
        return None;
    }

    let outer_fallback = outer
        .fallback
        .and_then(|body| pattern_sites::peel_body(body, true));
    let inner_fallback = inner
        .fallback
        .and_then(|body| pattern_sites::peel_body(body, true));
    if !(unit(outer_fallback.as_ref()) && unit(inner_fallback.as_ref()))
        && !outer_fallback
            .as_ref()
            .zip(inner_fallback.as_ref())
            .is_some_and(|(left, right)| same_tokens(left.syntax(), right.syntax()))
    {
        return None;
    }
    let message = match (inner.kind, outer.kind) {
        (BranchKind::Match, BranchKind::Match) => {
            "this `match` can be collapsed into the outer `match`"
        },
        (BranchKind::Match, BranchKind::IfLet) => {
            "this `match` can be collapsed into the outer `if let`"
        },
        (BranchKind::IfLet, BranchKind::Match) => {
            "this `if let` can be collapsed into the outer `match`"
        },
        (BranchKind::IfLet, BranchKind::IfLet) => {
            "this `if let` can be collapsed into the outer `if let`"
        },
    };
    Some(Candidate {
        lint: &LINT,
        range: ra_ap_syntax::TextRange::new(start, end),
        message,
    })
}

#[cfg(test)]
#[path = "tests/collapsible_match.rs"]
mod tests;
