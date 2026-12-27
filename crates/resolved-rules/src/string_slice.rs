use crate::indexing_slicing::Access;
use whippy_candidate::Candidate;
use whippy_evidence::{Answer, Facts, IndexArgument, IndexedCollection, Indexing};

pub static LINT: whippy_levels::Lint<'static> = whippy_levels::Lint {
    name: "clippy::string_slice",
    groups: &["clippy::restriction"],
    default: whippy_levels::Level::Allow,
};

#[must_use]
pub fn check(access: &Access, facts: &Facts) -> Option<Candidate> {
    let ask = access.ask();
    let Answer::Indexing(Some(Indexing {
        collection: IndexedCollection::StringLike,
        argument: IndexArgument::Range { .. },
    })) = facts.answer(ask.span, ask.want)?
    else {
        return None;
    };
    Some(Candidate {
        lint: &LINT,
        range: access.range,
        message: "indexing into a string may panic if the index is within a UTF-8 character",
    })
}

#[cfg(test)]
#[path = "tests/string_slice.rs"]
mod tests;
