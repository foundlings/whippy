//! Match boolean values directly and test standard enum variants without destructuring.
use crate::pattern_sites::{
    ask, bool_literal, complete_arms, conditional, holds, match_range, tuple_field,
    unparenthesized, variant_pattern_name,
};
use ra_ap_syntax::{AstNode, SyntaxNode, TextRange, ast};
use whippy_candidate::Candidate;
use whippy_evidence::{Ask, Facts, MatchesPattern, StandardVariant, Want};
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::redundant_pattern_matching",
    groups: &["clippy::style", "clippy::all", "clippy::default"],
    default: Level::Warn,
};

pub struct Test {
    pub range: TextRange,
    kind: TestKind,
}

enum TestKind {
    Boolean,
    MacroBoolean(Ask),
    Variant(Ask),
    Opposites(Ask, Ask),
}

impl Test {
    #[must_use]
    pub fn lower(node: &SyntaxNode) -> Option<Self> {
        if let Some(binding) = ast::LetExpr::cast(node.clone()) {
            return condition(node, &binding);
        }
        if let Some(call) = ast::MacroCall::cast(node.clone()) {
            return written_matches(&call);
        }
        matching(&ast::MatchExpr::cast(node.clone())?)
    }

    pub fn questions(&self) -> impl Iterator<Item = Ask> {
        match self.kind {
            TestKind::Boolean => [None, None],
            TestKind::MacroBoolean(ask) | TestKind::Variant(ask) => [Some(ask), None],
            TestKind::Opposites(left, right) => [Some(left), Some(right)],
        }
        .into_iter()
        .flatten()
    }

    #[must_use]
    pub fn check(&self, facts: &Facts) -> Option<Candidate> {
        if !self.questions().all(|ask| holds(facts, ask)) {
            return None;
        }
        Some(Candidate {
            lint: &LINT,
            range: self.range,
            message: match self.kind {
                TestKind::Boolean => "using `if let` to pattern match a bool",
                TestKind::MacroBoolean(_) => "using `matches!` to pattern match a bool",
                TestKind::Variant(_) | TestKind::Opposites(..) => "redundant pattern matching",
            },
        })
    }
}

fn written_matches(call: &ast::MacroCall) -> Option<Test> {
    if call.path()?.segment()?.name_ref()?.text() != "matches" {
        return None;
    }
    let tree = call.token_tree()?;
    let mut after_comma = false;
    for part in tree
        .syntax()
        .children_with_tokens()
        .filter(|part| !part.kind().is_trivia())
    {
        let token = part.into_token();
        if after_comma
            && let Some(pattern) = token.as_ref().and_then(|token| macro_pattern(token.text()))
        {
            let question = ask(call, Want::RedundantMatchesPattern(pattern));
            return Some(Test {
                range: call.syntax().text_range(),
                kind: match pattern {
                    MatchesPattern::Boolean => TestKind::MacroBoolean(question),
                    MatchesPattern::Variant(_) => TestKind::Variant(question),
                },
            });
        }
        after_comma = token.is_some_and(|token| token.text() == ",");
    }
    None
}

fn macro_pattern(token: &str) -> Option<MatchesPattern> {
    let variant = match token {
        "true" | "false" => return Some(MatchesPattern::Boolean),
        "Some" => StandardVariant::OptionSome,
        "None" => StandardVariant::OptionNone,
        "Ok" => StandardVariant::ResultOk,
        "Err" => StandardVariant::ResultErr,
        "Ready" => StandardVariant::PollReady,
        "Pending" => StandardVariant::PollPending,
        "V4" => StandardVariant::IpV4,
        "V6" => StandardVariant::IpV6,
        _ => return None,
    };
    Some(MatchesPattern::Variant(variant))
}

fn condition(node: &SyntaxNode, binding: &ast::LetExpr) -> Option<Test> {
    let parent = node.parent()?;
    if !ast::IfExpr::can_cast(parent.kind()) && !ast::WhileExpr::can_cast(parent.kind()) {
        return None;
    }
    let written = binding.pat()?;
    let pattern = unparenthesized(written.clone())?;
    if let ast::Pat::LiteralPat(literal) = &pattern
        && bool_literal(ast::Expr::Literal(literal.literal()?)).is_some()
    {
        return Some(Test {
            range: TextRange::new(
                binding.let_token()?.text_range().start(),
                node.text_range().end(),
            ),
            kind: TestKind::Boolean,
        });
    }
    let pattern = if let ast::Pat::RefPat(reference) = pattern {
        unparenthesized(reference.pat()?)?
    } else {
        pattern
    };
    if ast::WhileExpr::can_cast(parent.kind())
        && let ast::Expr::MethodCallExpr(call) = binding.expr()?
        && call.name_ref()?.text() == "next"
    {
        return None;
    }
    let variant = discarded_variant(&pattern, true)?;
    Some(Test {
        range: written.syntax().text_range(),
        kind: TestKind::Variant(ask(&pattern, Want::StandardVariant(variant))),
    })
}

fn matching(matching: &ast::MatchExpr) -> Option<Test> {
    let mut arms = complete_arms(matching)?.arms();
    let left = arms.next()?;
    let right = arms.next()?;
    if arms.next().is_some()
        || [&left, &right]
            .into_iter()
            .any(|arm| conditional(arm) || arm.guard().is_some())
    {
        return None;
    }
    if bool_literal(left.expr()?)? == bool_literal(right.expr()?)? {
        return None;
    }
    let left = unparenthesized(left.pat()?)?;
    let right = unparenthesized(right.pat()?)?;
    let variant = discarded_variant(&left, false)?;
    let left = ask(&left, Want::StandardVariant(variant));
    let kind = if matches!(right, ast::Pat::WildcardPat(_)) {
        TestKind::Variant(left)
    } else {
        let right_variant = discarded_variant(&right, false)?;
        if opposite(variant) != right_variant {
            return None;
        }
        TestKind::Opposites(left, ask(&right, Want::StandardVariant(right_variant)))
    };
    Some(Test {
        range: match_range(matching)?,
        kind,
    })
}

fn discarded_variant(pattern: &ast::Pat, allow_rest: bool) -> Option<StandardVariant> {
    let name = variant_pattern_name(pattern)?;
    let variant = match (name.as_str(), pattern) {
        ("None", ast::Pat::IdentPat(_) | ast::Pat::PathPat(_)) => {
            return Some(StandardVariant::OptionNone);
        },
        ("Pending", ast::Pat::IdentPat(_) | ast::Pat::PathPat(_)) => {
            return Some(StandardVariant::PollPending);
        },
        ("Some", ast::Pat::TupleStructPat(_)) => StandardVariant::OptionSome,
        ("Ok", ast::Pat::TupleStructPat(_)) => StandardVariant::ResultOk,
        ("Err", ast::Pat::TupleStructPat(_)) => StandardVariant::ResultErr,
        ("Ready", ast::Pat::TupleStructPat(_)) => StandardVariant::PollReady,
        ("V4", ast::Pat::TupleStructPat(_)) => StandardVariant::IpV4,
        ("V6", ast::Pat::TupleStructPat(_)) => StandardVariant::IpV6,
        _ => return None,
    };
    let ast::Pat::TupleStructPat(tuple) = pattern else {
        return None;
    };
    #[expect(
        clippy::wildcard_enum_match_arm,
        reason = "other patterns test or bind the payload"
    )]
    match unparenthesized(tuple_field(tuple)?)? {
        ast::Pat::WildcardPat(_) => Some(variant),
        ast::Pat::RestPat(_) if allow_rest => Some(variant),
        _ => None,
    }
}

fn opposite(variant: StandardVariant) -> StandardVariant {
    match variant {
        StandardVariant::OptionSome => StandardVariant::OptionNone,
        StandardVariant::OptionNone => StandardVariant::OptionSome,
        StandardVariant::ResultOk => StandardVariant::ResultErr,
        StandardVariant::ResultErr => StandardVariant::ResultOk,
        StandardVariant::PollReady => StandardVariant::PollPending,
        StandardVariant::PollPending => StandardVariant::PollReady,
        StandardVariant::IpV4 => StandardVariant::IpV6,
        StandardVariant::IpV6 => StandardVariant::IpV4,
    }
}

#[cfg(test)]
#[path = "tests/redundant_pattern_matching.rs"]
mod tests;
