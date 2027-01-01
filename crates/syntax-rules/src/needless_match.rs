//! Written match and if-let expressions that reconstruct their scrutinee.
use crate::{if_same_then_else::same_tokens, pattern_sites};
use ra_ap_syntax::{
    AstNode, SyntaxNode, TextRange, ast,
    ast::{HasArgList, HasName},
};
use whippy_candidate::Candidate;
use whippy_evidence::{Answer, Ask, Facts, Span, Want};
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::needless_match",
    groups: &["clippy::all", "clippy::complexity", "clippy::default"],
    default: Level::Warn,
};

pub struct Rebuilt {
    pub range: TextRange,
    pub replacement: Option<String>,
    expression: TextRange,
    kind: Kind,
}

enum Kind {
    Match,
    IfLet,
}

impl Rebuilt {
    #[must_use]
    pub fn lower(node: &SyntaxNode) -> Option<Self> {
        let (kind, start) = if let Some(matching) = ast::MatchExpr::cast(node.clone()) {
            let input = matching.expr()?;
            let mut arms = pattern_sites::complete_arms(&matching)?.arms().peekable();
            arms.next_if(|arm| identical_arm(arm, &input))?;
            arms.peek()?;
            if !arms.all(|arm| identical_arm(&arm, &input)) {
                return None;
            }
            (Kind::Match, matching.match_token()?.text_range().start())
        } else {
            let branch = ast::IfExpr::cast(node.clone())?;
            if node.parent().and_then(ast::IfExpr::cast).is_some_and(|parent| {
                matches!(parent.else_branch(), Some(ast::ElseBranch::IfExpr(other)) if other == branch)
            }) {
                return None;
            }
            let ast::Expr::LetExpr(condition) = branch.condition()? else {
                return None;
            };
            let input = condition.expr()?;
            if !identical_if_let(&branch, &input) {
                return None;
            }
            (Kind::IfLet, branch.if_token()?.text_range().start())
        };
        let expression = node.text_range();
        Some(Self {
            range: TextRange::new(start, expression.end()),
            replacement: if matches!(&kind, Kind::Match)
                && matches!(
                    ast::MatchExpr::cast(node.clone())?.expr()?,
                    ast::Expr::PathExpr(_)
                ) {
                Some(
                    ast::MatchExpr::cast(node.clone())?
                        .expr()?
                        .syntax()
                        .text()
                        .to_string(),
                )
            } else {
                None
            },
            expression,
            kind,
        })
    }

    #[must_use]
    pub fn question(&self) -> Ask {
        Ask {
            span: Span {
                start: self.expression.start().into(),
                end: self.expression.end().into(),
            },
            want: Want::IdentityMatch,
        }
    }

    #[must_use]
    pub fn check(&self, facts: &Facts) -> Option<Candidate> {
        let Ask { span, want } = self.question();
        matches!(facts.answer(span, want), Some(Answer::Holds(true))).then_some(Candidate {
            lint: &LINT,
            range: self.range,
            message: match self.kind {
                Kind::Match => "this match expression is unnecessary",
                Kind::IfLet => "this if-let expression is unnecessary",
            },
        })
    }
}

fn identical_arm(arm: &ast::MatchArm, input: &ast::Expr) -> bool {
    if arm.guard().is_some_and(|guard| {
        !guard
            .syntax()
            .children()
            .find_map(ast::Expr::cast)
            .is_some_and(simple_path)
    }) || pattern_sites::conditional(arm)
    {
        return false;
    }
    arm.pat()
        .and_then(pattern_sites::unparenthesized)
        .zip(
            arm.expr()
                .and_then(|body| pattern_sites::peel_body(body, false)),
        )
        .is_some_and(|(pattern, body)| {
            if matches!(pattern, ast::Pat::WildcardPat(_)) {
                crate::ifs_same_cond::stable(input) && same_tokens(input.syntax(), body.syntax())
            } else {
                reconstruction(pattern, body)
            }
        })
}

fn identical_if_let(branch: &ast::IfExpr, input: &ast::Expr) -> bool {
    let Some(ast::Expr::LetExpr(condition)) = branch.condition() else {
        return false;
    };
    if !condition
        .expr()
        .is_some_and(|expr| same_tokens(expr.syntax(), input.syntax()))
        || !condition
            .pat()
            .zip(branch.then_branch())
            .is_some_and(|(pat, body)| {
                pattern_sites::peel_body(ast::Expr::BlockExpr(body), false)
                    .is_some_and(|body| reconstruction(pat, body))
            })
    {
        return false;
    }
    match branch.else_branch() {
        Some(ast::ElseBranch::IfExpr(next)) => {
            crate::ifs_same_cond::stable(input) && identical_if_let(&next, input)
        },
        Some(ast::ElseBranch::Block(block)) => {
            pattern_sites::peel_body(ast::Expr::BlockExpr(block), false).is_some_and(|body| {
                (crate::ifs_same_cond::stable(input) && same_tokens(input.syntax(), body.syntax()))
                    || (condition.pat().is_some_and(is_some)
                        && matches!(body, ast::Expr::PathExpr(path) if path.path().is_some_and(
                            |path| path.syntax().text() == "None")))
            })
        },
        None => false,
    }
}

fn is_some(pattern: ast::Pat) -> bool {
    matches!(pattern, ast::Pat::TupleStructPat(tuple)
        if tuple.path().is_some_and(|path| path.syntax().text() == "Some"))
}

fn reconstruction(pattern: ast::Pat, body: ast::Expr) -> bool {
    let Some(pattern) = pattern_sites::unparenthesized(pattern) else {
        return false;
    };
    match (pattern, body) {
        (ast::Pat::IdentPat(binding), ast::Expr::PathExpr(path)) => {
            binding.ref_token().is_none()
                && binding.name().zip(path.path()).is_some_and(|(name, path)| {
                    path.qualifier().is_none()
                        && path.coloncolon_token().is_none()
                        && same_tokens(name.syntax(), path.syntax())
                })
        },
        (ast::Pat::PathPat(pattern), ast::Expr::PathExpr(path)) => pattern
            .path()
            .zip(path.path())
            .is_some_and(|(pattern, path)| same_tokens(pattern.syntax(), path.syntax())),
        (ast::Pat::LiteralPat(pattern), ast::Expr::Literal(value)) => {
            same_tokens(pattern.syntax(), value.syntax())
        },
        (ast::Pat::TupleStructPat(pattern), ast::Expr::CallExpr(call)) => {
            let Some(ast::Expr::PathExpr(callee)) = call.expr() else {
                return false;
            };
            let Some((pattern_path, call_path)) = pattern.path().zip(callee.path()) else {
                return false;
            };
            if !same_constructor_path(&pattern_path, &call_path) {
                return false;
            }
            let Some(args) = call.arg_list() else {
                return false;
            };
            let mut actual = args.args();
            pattern.fields().all(|pat| {
                actual
                    .next()
                    .is_some_and(|value| reconstruction(pat, value))
            }) && actual.next().is_none()
        },
        _ => false,
    }
}

fn simple_path(expr: ast::Expr) -> bool {
    matches!(expr, ast::Expr::PathExpr(path) if path.path().is_some_and(|path| {
        path.qualifier().is_none()
    }))
}

fn same_constructor_path(pattern: &ast::Path, call: &ast::Path) -> bool {
    let Some(pattern_segment) = pattern.segment() else {
        return false;
    };
    let Some(call_segment) = call.segment() else {
        return false;
    };
    let same_qualifier = match (pattern.qualifier(), call.qualifier()) {
        (Some(left), Some(right)) => same_tokens(left.syntax(), right.syntax()),
        (None, None) => true,
        _ => false,
    };
    same_qualifier
        && pattern_segment
            .name_ref()
            .zip(call_segment.name_ref())
            .is_some_and(|(left, right)| same_tokens(left.syntax(), right.syntax()))
}

#[cfg(test)]
#[path = "tests/needless_match.rs"]
mod tests;
