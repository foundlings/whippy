//! Find integer alternatives whose union is a single closed interval.
use ra_ap_syntax::{
    AstNode, SyntaxNode,
    ast::{self, LiteralKind, Pat, RangeItem, RangeOp},
};
use whippy_candidate::Candidate;
use whippy_levels::{Level, Lint};
use crate::range_literals::{Integer, magnitude};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::manual_range_patterns",
    groups: &["clippy::all", "clippy::complexity"],
    default: Level::Warn,
};

fn integer(mut pattern: Pat) -> Option<Integer> {
    while let Pat::ParenPat(paren) = pattern {
        pattern = paren.pat()?;
    }
    let Pat::LiteralPat(pat) = pattern else {
        return None;
    };
    let LiteralKind::IntNumber(number) = pat.literal()?.kind() else {
        return None;
    };
    Some(Integer::from_magnitude(
        magnitude(&number)?,
        pat.minus_token().is_some(),
    ))
}

fn interval(mut pattern: Pat) -> Option<((Integer, Integer), u8)> {
    while let Pat::ParenPat(paren) = pattern {
        pattern = paren.pat()?;
    }
    if let Pat::RangePat(range) = pattern {
        let first = integer(range.start()?)?;
        let mut last = integer(range.end()?)?;
        if matches!(range.op_kind()?, RangeOp::Exclusive) {
            last = last.predecessor()?;
        }
        (first <= last).then_some(((first, last), 2))
    } else {
        let value = integer(pattern)?;
        Some(((value, value), 1))
    }
}

#[must_use]
pub fn check(node: &SyntaxNode) -> Option<Candidate> {
    if !ast::OrPat::can_cast(node.kind()) {
        return None;
    }
    let pattern = ast::OrPat::cast(node.clone())?;
    let mut intervals = Vec::new();
    let mut weight = 0_u8;
    for alternative in pattern.pats() {
        let (bounds, count) = interval(alternative)?;
        intervals.push(bounds);
        // A written range counts like two alternatives, even with equal bounds.
        weight = weight.saturating_add(count);
    }
    if weight < 3 || intervals.len() < 2 {
        return None;
    }
    intervals.sort_unstable();
    let mut sorted = intervals.into_iter();
    let (_, mut highest) = sorted.next()?;
    for (first, last) in sorted {
        if first > highest && highest.successor() != Some(first) {
            return None;
        }
        highest = highest.max(last);
    }
    Some(Candidate {
        lint: &LINT,
        range: node.text_range(),
        message: "this OR pattern can be rewritten using a range",
    })
}

#[cfg(test)]
#[path = "tests/manual_range_patterns.rs"]
mod tests;
