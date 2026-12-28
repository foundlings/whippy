//! Recognize ordered lint levels. Policy precedence lives in whippy-levels.
use std::ffi::{OsStr, OsString};
use whippy_levels::Level;
use crate::diagnostic::SetupError;

const OPTIONS: [(&str, &str, Level); 4] = [
    ("-A", "--allow", Level::Allow),
    ("-W", "--warn", Level::Warn),
    ("-D", "--deny", Level::Deny),
    ("-F", "--forbid", Level::Forbid),
];

fn valid(segment: &str) -> bool {
    let mut chars = segment.bytes();
    chars
        .next()
        .is_some_and(|c| c.is_ascii_alphabetic() || c == b'_')
        && chars.all(|c| c.is_ascii_alphanumeric() || matches!(c, b'_' | b'-'))
}

pub fn parse<'a>(
    arg: &'a OsStr,
    remaining: &mut impl Iterator<Item = &'a OsString>,
) -> Result<Option<(Level, &'a str)>, SetupError> {
    let Some(text) = arg.to_str() else {
        return Ok(None);
    };
    for (short, long, level) in OPTIONS {
        let value = if text == short || text == long {
            remaining.next().and_then(|value| value.to_str())
        } else if let Some(value) = text
            .strip_prefix(short)
            .or_else(|| text.strip_prefix(long)?.strip_prefix('='))
        {
            Some(value)
        } else {
            continue;
        };
        let name = value
            .filter(|name| name.split("::").all(valid))
            .ok_or_else(|| SetupError::Arguments(arg.to_owned()))?;
        return Ok(Some((level, name)));
    }
    Ok(None)
}

#[cfg(test)]
#[path = "tests/lint_flags.rs"]
mod tests;
