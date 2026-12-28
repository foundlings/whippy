use whippy_candidate::Candidate;

use crate::file_options::{Flag, Setting, Value};

pub static LINT: whippy_levels::Lint<'static> = whippy_levels::Lint {
    name: "clippy::suspicious_open_options",
    groups: &["clippy::suspicious", "clippy::all", "clippy::default"],
    default: whippy_levels::Level::Warn,
};

pub(crate) fn check(settings: &[Setting]) -> Option<Candidate> {
    let first = |flag| settings.iter().rev().find(|setting| setting.flag == flag);
    let create = first(Flag::Create)?;
    (create.value == Value::True
        && first(Flag::Truncate).is_none()
        && first(Flag::Append).is_none_or(|append| append.value == Value::False))
    .then_some(Candidate {
        lint: &LINT,
        range: create.range,
        message: "file opened with `create`, but `truncate` behavior not defined",
    })
}

#[cfg(test)]
#[path = "tests/suspicious_open_options.rs"]
mod tests;
