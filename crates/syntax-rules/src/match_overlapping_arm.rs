//! Sort integer endpoints, then detect the first pair that fails to nest.
//! Only matches with unresolved endpoints need a worker request.
use std::cmp::Reverse;
use ra_ap_syntax::{
    AstNode, SyntaxNode, TextRange,
    ast::{self, HasAttrs, LiteralKind, Pat, RangeItem, RangeOp},
};
use whippy_candidate::Candidate;
use whippy_evidence::{Answer, Ask, Constant, Facts, Span, Want};
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::match_overlapping_arm",
    groups: &["clippy::style", "clippy::all"],
    default: Level::Warn,
};

/// Negative magnitudes sort backwards. Keep u128 values above i128::MAX.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Position {
    Below,
    Negative(Reverse<u128>),
    Nonnegative(u128),
    Above,
}

impl Position {
    fn integer(magnitude: u128, negative: bool) -> Self {
        if negative && magnitude != 0 {
            Self::Negative(Reverse(magnitude))
        } else {
            Self::Nonnegative(magnitude)
        }
    }
}

#[derive(Clone, Copy)]
enum Bound {
    Literal(Position),
    Deferred(Span),
}

fn bound(pattern: &Pat) -> Option<Bound> {
    if let Pat::LiteralPat(pat) = pattern {
        let LiteralKind::IntNumber(number) = pat.literal()?.kind() else {
            return None;
        };
        if let Ok(magnitude) = number.value() {
            return Some(Bound::Literal(Position::integer(
                magnitude,
                pat.minus_token().is_some(),
            )));
        }
        // Preserve the invalid-literal reason through the worker protocol.
    } else if !matches!(pattern, Pat::PathPat(_) | Pat::IdentPat(_)) {
        return None;
    }
    let range = pattern.syntax().text_range();
    Some(Bound::Deferred(Span {
        start: range.start().into(),
        end: range.end().into(),
    }))
}

impl Bound {
    fn question(self) -> Option<Ask> {
        match self {
            Self::Literal(_) => None,
            Self::Deferred(span) => Some(Ask {
                span,
                want: Want::PatternInteger,
            }),
        }
    }
    fn resolve(self, facts: &Facts) -> Option<Position> {
        match self {
            Self::Literal(value) => Some(value),
            Self::Deferred(span) => {
                let Answer::Constant(Constant::Integer(value)) =
                    facts.answer(span, Want::PatternInteger)?
                else {
                    return None;
                };
                Some(Position::integer(value.unsigned_abs(), value.is_negative()))
            },
        }
    }
}

enum Pattern {
    Single(Bound),
    Range {
        start: Bound,
        end: Bound,
        op: RangeOp,
    },
}

fn lower(pattern: &Pat) -> Option<Pattern> {
    if let Pat::RangePat(interval) = pattern {
        let start = match interval.start() {
            Some(value) => bound(&value)?,
            None => Bound::Literal(Position::Below),
        };
        let end = match interval.end() {
            Some(value) => bound(&value)?,
            None => Bound::Literal(Position::Above),
        };
        Some(Pattern::Range {
            start,
            end,
            op: interval.op_kind()?,
        })
    } else {
        bound(pattern).map(Pattern::Single)
    }
}

pub struct Intervals {
    pub range: TextRange,
    arms: Vec<(TextRange, Pattern)>,
}

impl Intervals {
    #[must_use]
    pub fn lower(node: &SyntaxNode) -> Option<Self> {
        if !ast::MatchArmList::can_cast(node.kind()) {
            return None;
        }
        let list = ast::MatchArmList::cast(node.clone())?;
        let mut arms = Vec::new();
        let mut numeric = false;
        for arm in list.arms() {
            if arm.attrs().next().is_some() {
                return None;
            }
            if arm.guard().is_some() {
                continue;
            }
            let pattern = arm.pat()?;
            if matches!(pattern, Pat::WildcardPat(_) | Pat::OrPat(_)) {
                continue;
            }
            let value = lower(&pattern)?;
            numeric |= matches!(
                value,
                Pattern::Single(Bound::Literal(_)) | Pattern::Range { .. }
            );
            arms.push((pattern.syntax().text_range(), value));
        }
        (numeric && arms.len() > 1).then_some(Self {
            range: node.text_range(),
            arms,
        })
    }

    pub fn asks(&self) -> impl Iterator<Item = Ask> + '_ {
        self.arms
            .iter()
            .flat_map(|(_, pattern)| match pattern {
                Pattern::Single(value) => [value.question(), None],
                Pattern::Range { start, end, .. } => [start.question(), end.question()],
            })
            .flatten()
    }

    #[must_use]
    pub fn check(&self, facts: &Facts) -> Option<Candidate> {
        // A half-open interval ends before a start at the same value. An
        // inclusive interval ends after it. Equal edges stay in source order.
        #[derive(PartialEq, Eq, PartialOrd, Ord, Clone, Copy)]
        enum Edge {
            ExclusiveEnd,
            Start,
            InclusiveEnd,
        }
        let mut edges = Vec::new();
        for (site, pattern) in &self.arms {
            let (start, end, edge) = match pattern {
                Pattern::Single(Bound::Deferred(span))
                    if matches!(
                        facts.answer(*span, Want::PatternInteger),
                        Some(Answer::Constant(Constant::Runtime))
                    ) =>
                {
                    continue;
                },
                Pattern::Single(value) => {
                    let x = value.resolve(facts)?;
                    (x, x, Edge::InclusiveEnd)
                },
                Pattern::Range { start, end, op } => {
                    let edge = match op {
                        RangeOp::Exclusive => Edge::ExclusiveEnd,
                        RangeOp::Inclusive => Edge::InclusiveEnd,
                    };
                    (start.resolve(facts)?, end.resolve(facts)?, edge)
                },
            };
            if (end, edge) <= (start, Edge::Start) {
                return None;
            }
            edges.push((start, Edge::Start, *site));
            edges.push((end, edge, *site));
        }
        edges.sort_by_key(|&(value, kind, _)| (value, kind));
        let mut open = Vec::new();
        for (_, edge, range) in edges {
            match edge {
                Edge::Start => open.push(range),
                Edge::InclusiveEnd | Edge::ExclusiveEnd => {
                    if open.pop()? != range {
                        return Some(Candidate {
                            lint: &LINT,
                            range,
                            message: "some ranges overlap",
                        });
                    }
                },
            }
        }
        None
    }
}

#[cfg(test)]
#[path = "tests/match_overlapping_arm.rs"]
mod tests;
