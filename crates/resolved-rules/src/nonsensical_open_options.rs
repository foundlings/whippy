use whippy_candidate::Candidate;

use crate::file_options::{Flag, Setting, Value};
use ra_ap_syntax::TextRange;

pub static LINT: whippy_levels::Lint<'static> = whippy_levels::Lint {
    name: "clippy::nonsensical_open_options",
    groups: &["clippy::correctness", "clippy::all", "clippy::default"],
    default: whippy_levels::Level::Deny,
};

fn duplicate(flag: Flag) -> &'static str {
    match flag {
        Flag::Append => "the method `append` is called more than once",
        Flag::Create => "the method `create` is called more than once",
        Flag::CreateNew => "the method `create_new` is called more than once",
        Flag::Read => "the method `read` is called more than once",
        Flag::Truncate => "the method `truncate` is called more than once",
        Flag::Write => "the method `write` is called more than once",
    }
}

pub(crate) fn check(range: TextRange, settings: &[Setting], findings: &mut Vec<Candidate>) {
    let mut first = std::collections::BTreeMap::new();
    let candidate = |range, message| Candidate {
        lint: &LINT,
        range,
        message,
    };
    for setting in settings {
        if let Some(later) = first.insert(setting.flag, setting) {
            findings.push(candidate(later.range, duplicate(setting.flag)));
        }
    }
    let value = |flag| first.get(&flag).map(|setting| setting.value);
    if value(Flag::Truncate) == Some(Value::True) {
        if value(Flag::Read) == Some(Value::True)
            && matches!(value(Flag::Write), None | Some(Value::False))
        {
            findings.push(candidate(range, "file opened with `truncate` and `read`"));
        }
        if value(Flag::Append) == Some(Value::True) {
            findings.push(candidate(range, "file opened with `append` and `truncate`"));
        }
    }
}

#[cfg(test)]
#[path = "tests/nonsensical_open_options.rs"]
mod tests;
