use ra_ap_syntax::{
    AstToken, TextRange,
    ast::{self, IsString},
};
use whippy_candidate::Candidate;
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::deprecated_semver",
    groups: &["clippy::all", "clippy::correctness", "clippy::default"],
    default: Level::Deny,
};

#[must_use]
pub fn check(attr: &ast::Attr) -> Option<Candidate> {
    let (name, tree) = attr.as_simple_call()?;
    if name != "deprecated" {
        return None;
    }
    let (range, literal) = crate::attribute_arguments::split(&tree).find_map(|arg| {
        let [key, eq, value] = arg.as_slice() else {
            return None;
        };
        let (key, eq, value) = (key.as_token()?, eq.as_token()?, value.as_token()?);
        if key.text() != "since" || eq.text() != "=" {
            return None;
        }
        Some((
            TextRange::new(key.text_range().start(), value.text_range().end()),
            ast::String::cast(value.clone())?,
        ))
    })?;
    literal.text_range_between_quotes()?;
    let value = literal.text_without_quotes();
    if !literal.is_raw() && value.contains('\\') {
        return None;
    }
    (value != "TBD" && !semver(value)).then_some(Candidate {
        lint: &LINT,
        range,
        message: "the since field must contain a semver-compliant version",
    })
}

fn semver(value: &str) -> bool {
    let (base, build) = value
        .split_once('+')
        .map_or((value, None), |(base, suffix)| (base, Some(suffix)));
    let (core, prerelease) = base
        .split_once('-')
        .map_or((base, None), |(core, suffix)| (core, Some(suffix)));
    let mut numbers = core.split('.');
    (0_u8..3).all(|_| {
        numbers
            .next()
            .is_some_and(|part| digits(part) && !leading_zero(part) && part.parse::<u64>().is_ok())
    }) && numbers.next().is_none()
        && prerelease.is_none_or(|suffix| identifiers(suffix, true))
        && build.is_none_or(|suffix| identifiers(suffix, false))
}

fn digits(value: &str) -> bool {
    !value.is_empty() && value.bytes().all(|byte| byte.is_ascii_digit())
}

fn leading_zero(value: &str) -> bool {
    value.len() > 1 && value.starts_with('0')
}

fn identifiers(value: &str, prerelease: bool) -> bool {
    value.split('.').all(|part| {
        !part.is_empty()
            && part
                .bytes()
                .all(|byte| byte.is_ascii_alphanumeric() || byte == b'-')
            && !(prerelease && leading_zero(part) && digits(part))
    })
}

#[cfg(test)]
#[path = "tests/deprecated_semver.rs"]
mod tests;
