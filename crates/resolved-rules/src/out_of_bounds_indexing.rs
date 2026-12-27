use crate::indexing_slicing::Access;
use whippy_candidate::Candidate;
use whippy_evidence::{Answer, Constant, Facts, IndexArgument, IndexedCollection, Indexing, RangeEnd};

pub static LINT: whippy_levels::Lint<'static> = whippy_levels::Lint {
    name: "clippy::out_of_bounds_indexing",
    groups: &["clippy::all", "clippy::correctness", "clippy::default"],
    default: whippy_levels::Level::Deny,
};

#[must_use]
pub fn check(access: &Access, facts: &Facts) -> Option<Candidate> {
    let Answer::Indexing(Some(Indexing {
        collection: IndexedCollection::Array {
            length: Some(length),
        },
        argument,
    })) = facts.answer(access.ask().span, access.ask().want)?
    else {
        return None;
    };
    match argument {
        IndexArgument::Element(Constant::Integer(index))
            if element_out_of_bounds(*index, *length) =>
        {
            Some(candidate(access.range, "index is out of bounds"))
        },
        IndexArgument::Range { start, end } => {
            if start.is_some_and(|bound| start_out_of_bounds(bound, *length)) {
                Some(candidate(access.range_start?, "range is out of bounds"))
            } else if end_out_of_bounds(end, *length) {
                Some(candidate(access.range_end?, "range is out of bounds"))
            } else {
                None
            }
        },
        IndexArgument::Element(_) => None,
    }
}

fn element_out_of_bounds(index: i128, length: usize) -> bool {
    usize::try_from(index).is_ok_and(|index| index >= length)
}

fn start_out_of_bounds(bound: Constant, length: usize) -> bool {
    matches!(bound, Constant::Integer(index)
        if usize::try_from(index).is_ok_and(|index| index > length))
}

fn end_out_of_bounds(end: &RangeEnd, length: usize) -> bool {
    let (bound, inclusive) = match end {
        RangeEnd::Unbounded => return false,
        RangeEnd::Exclusive(bound) => (*bound, false),
        RangeEnd::Inclusive(bound) => (*bound, true),
    };
    matches!(bound, Constant::Integer(index)
        if usize::try_from(index).is_ok_and(|index| index > length || (inclusive && index == length)))
}

fn candidate(range: ra_ap_syntax::TextRange, message: &'static str) -> Candidate {
    Candidate {
        lint: &LINT,
        range,
        message,
    }
}

#[cfg(test)]
#[path = "tests/out_of_bounds_indexing.rs"]
mod tests;
