use crate::{Calling, ask};
use whippy_candidate::Candidate;
use whippy_evidence::{Ask, Facts, Want};

/// A compiler lint, not one of Clippy's.
pub static LINT: whippy_levels::Lint<'static> = whippy_levels::Lint {
    name: "dropping_copy_types",
    groups: &[],
    default: whippy_levels::Level::Warn,
};

#[must_use]
pub fn question(site: Calling) -> Ask {
    ask(site.range, Want::DropsCopy)
}

#[must_use]
pub fn check(site: Calling, facts: &Facts) -> Option<Candidate> {
    if site.drop_exempt_match_arm {
        return None;
    }
    let asked = question(site);
    facts.holds(asked.span, asked.want).then_some(Candidate {
        lint: &LINT,
        range: site.range,
        message: "calls to `std::mem::drop` with a value that implements `Copy` does nothing",
    })
}
