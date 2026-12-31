//! Nested matches or if-let branches whose fallback belongs to the outer pattern.
use crate::{if_same_then_else::same_tokens, maybe_flow_support, msrv, pattern_sites};
use whippy_evidence::{Answer, Ask, Facts, StandardVariant, Type, Want};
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
    guard: Option<ast::Expr>,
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
            guard: None,
        },
    ))
}

fn match_branch(
    matching: &ast::MatchExpr,
    outer: bool,
    questions: &mut Vec<Ask>,
) -> Option<Branch> {
    let mut arms = pattern_sites::complete_arms(matching)?.arms();
    let first = arms.next()?;
    let mut last = arms.next()?;
    for next in arms {
        if !outer
            || pattern_sites::conditional(&last)
            || last.guard().is_none()
            || !matches!(last.pat()?, ast::Pat::WildcardPat(_))
        {
            return None;
        }
        last = next;
    }
    if (!outer && first.guard().is_some())
        || last.guard().is_some()
        || pattern_sites::conditional(&first)
        || pattern_sites::conditional(&last)
    {
        return None;
    }
    let fallback = pattern_sites::unparenthesized(last.pat()?)?;
    if maybe_flow_support::is_variant_name(&fallback, "None") {
        questions.push(maybe_flow_support::variant(
            &fallback,
            StandardVariant::OptionNone,
        ));
    } else if !matches!(fallback, ast::Pat::WildcardPat(_)) {
        return None;
    }
    Some(Branch {
        pattern: first.pat()?,
        body: first.expr()?,
        fallback: Some(last.expr()?),
        kind: BranchKind::Match,
        guard: first.guard().and_then(|guard| guard.condition()),
    })
}

fn binding(mut subject: ast::Expr, questions: &mut Vec<Ask>) -> Option<ast::NameRef> {
    loop {
        #[expect(
            clippy::wildcard_enum_match_arm,
            reason = "Only dereference and reference wrappers are peeled before checking the name"
        )]
        let next = match pattern_sites::peel_body(subject, false)? {
            ast::Expr::RefExpr(reference) if reference.raw_token().is_none() => reference.expr()?,
            ast::Expr::PrefixExpr(prefix) if prefix.op_kind() == Some(ast::UnaryOp::Deref) => {
                let operand = prefix.expr()?;
                questions.push(pattern_sites::ask(&operand, Want::Type));
                operand
            },
            expr => return plain_name(expr),
        };
        subject = next;
    }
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
            || ast::MacroCall::cast(node)
                .and_then(|call| call.token_tree())
                .is_some_and(|tree| {
                    tree.syntax()
                        .descendants_with_tokens()
                        .filter_map(ra_ap_syntax::NodeOrToken::into_token)
                        .any(|token| {
                            let text = token.text();
                            if token.kind() == ra_ap_syntax::SyntaxKind::STRING {
                                // Literal prose does not capture a local. A formatting
                                // field can reference it as the value, width or precision.
                                text.split('{').skip(1).any(|field| {
                                    field.split('}').next().is_some_and(|spec| {
                                        spec.split(|c: char| !c.is_alphanumeric() && c != '_')
                                            .any(|word| word == name)
                                    })
                                })
                            } else {
                                text == name
                            }
                        })
                })
    })
}

pub struct Nested {
    pub candidate: Candidate,
    pub questions: Vec<Ask>,
    inherited_or: bool,
}

impl Nested {
    #[must_use]
    pub fn check(&self, facts: Option<&Facts>, configured: Option<&str>) -> Option<Candidate> {
        if self.inherited_or
            && configured.is_some_and(|version| !msrv::parse(version).is_some_and(|v| v >= (1, 53)))
        {
            return None;
        }
        for question in &self.questions {
            let facts = facts?;
            if question.want == Want::Type {
                if !matches!(
                    facts.answer(question.span, question.want),
                    Some(Answer::Type(Type::Reference(_)))
                ) {
                    return None;
                }
            } else if !facts.holds(question.span, question.want) {
                return None;
            }
        }
        Some(Candidate {
            lint: &LINT,
            range: self.candidate.range,
            message: self.candidate.message,
        })
    }
}

#[must_use]
pub fn lower(node: &SyntaxNode) -> Option<Nested> {
    let mut questions = Vec::new();
    let outer = if let Some(matching) = ast::MatchExpr::cast(node.clone()) {
        match_branch(&matching, true, &mut questions)?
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
            match_branch(&matching, false, &mut questions)?,
        ),
        ast::Expr::IfExpr(branch) => {
            let (subject, inner) = if_let(&branch)?;
            (branch.if_token()?.text_range().start(), subject, inner)
        },
        _ => return None,
    };
    let name = binding(subject, &mut questions)?;
    let shadows = inner
        .pattern
        .syntax()
        .descendants()
        .filter_map(ast::IdentPat::cast)
        .any(|pat| pat.name().is_some_and(|id| id.text() == name.text()));
    let inherited_or = if matches!(
        pattern_sites::unparenthesized(inner.pattern)?,
        ast::Pat::OrPat(_)
    ) {
        match msrv::inherited(node)? {
            msrv::Msrv::Explicit(major, minor) if (major, minor) < (1, 53) => return None,
            msrv::Msrv::Explicit(..) => false,
            msrv::Msrv::Unspecified => true,
        }
    } else {
        false
    };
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
        || outer
            .guard
            .as_ref()
            .is_some_and(|guard| mentions(guard, &name))
        || (!shadows && mentions(&inner.body, &name))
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
    Some(Nested {
        candidate: Candidate {
            lint: &LINT,
            range: ra_ap_syntax::TextRange::new(start, end),
            message,
        },
        questions,
        inherited_or,
    })
}

#[cfg(test)]
#[path = "tests/collapsible_match.rs"]
mod tests;
