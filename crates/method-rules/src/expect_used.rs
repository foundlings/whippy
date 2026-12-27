pub static LINT: whippy_levels::Lint<'static> = whippy_levels::Lint {
    name: "clippy::expect_used",
    groups: &["clippy::restriction"],
    default: whippy_levels::Level::Allow,
};
use crate::Evidence;
use whippy_candidate::Candidate;
use whippy_clippy_config::settings::Settings;

#[must_use]
pub fn check(evidence: &Evidence<'_>, settings: &Settings) -> Option<Candidate> {
    let owner = evidence.checked_owner()?;
    if settings.allow_expect_in_consts && matches!(evidence.site.context, crate::Context::Constant)
    {
        return None;
    }
    Some(Candidate {
        lint: &LINT,
        range: evidence.site.range,
        message: match owner {
            crate::Owner::Option => "used expect() on an Option value",
            crate::Owner::Result => "used a panicking expect method on a Result value",
        },
    })
}

#[cfg(test)]
#[path = "tests/expect_used.rs"]
mod tests;
