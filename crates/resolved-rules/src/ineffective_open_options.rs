use whippy_candidate::Candidate;

use crate::file_options::{Flag, Setting, Value};
use ra_ap_syntax::TextRange;

pub static LINT: whippy_levels::Lint<'static> = whippy_levels::Lint {
    name: "clippy::ineffective_open_options",
    groups: &["clippy::suspicious", "clippy::all", "clippy::default"],
    default: whippy_levels::Level::Warn,
};

pub(crate) fn check(settings: &[Setting]) -> Option<(Candidate, TextRange, TextRange)> {
    let mut append = None;
    let mut write = None;
    for setting in settings {
        if setting.block_value == Value::True {
            match (setting.flag, setting.dot) {
                (Flag::Append, _) => append = Some(setting.call),
                (Flag::Write, Some(dot)) => {
                    write = Some((TextRange::new(dot, setting.range.end()), setting.call));
                },
                (Flag::Create | Flag::CreateNew | Flag::Read | Flag::Truncate, _)
                | (Flag::Write, None) => {},
            }
        }
    }
    let (range, write) = write?;
    Some((
        Candidate {
            lint: &LINT,
            range,
            message: "unnecessary use of `.write(true)` because there is `.append(true)`",
        },
        write,
        append?,
    ))
}

#[cfg(test)]
#[path = "tests/ineffective_open_options.rs"]
mod tests;
