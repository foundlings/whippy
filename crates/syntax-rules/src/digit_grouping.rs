//! Classify the first issue in a numeric literal's digit groups.
use ra_ap_syntax::{TextRange, ast::Radix};

use crate::numeric_token::{NumericLiteral, Spelling};

#[derive(PartialEq, Eq)]
pub(crate) enum Issue {
    Inconsistent,
    Unusual,
    Large,
    Unreadable,
}

pub struct GroupingIssue {
    pub(crate) issue: Issue,
    pub(crate) range: TextRange,
}

impl GroupingIssue {
    #[must_use]
    pub fn lower(literal: &NumericLiteral<'_>) -> Option<Self> {
        let issue = match literal.spelling {
            Spelling::Integer { radix, digits } => {
                let digits = literal.without_suffix_separator(digits);
                if radix == Radix::Decimal {
                    decimal_issue(digits, "")
                } else {
                    radix_issue(radix, digits)
                }
            },
            Spelling::Float { mantissa, exponent } => {
                let mantissa = if exponent.is_some() {
                    mantissa.strip_suffix('_').unwrap_or(mantissa)
                } else {
                    literal.without_suffix_separator(mantissa)
                };
                let (integer, fraction) = mantissa.split_once('.').unwrap_or((mantissa, ""));
                decimal_issue(integer, fraction)
            },
        }?;
        Some(Self {
            issue,
            range: literal.range,
        })
    }
}

enum Groups {
    Plain(usize),
    Separated(usize),
}

impl Groups {
    fn issue(&self) -> Option<Issue> {
        match *self {
            Self::Plain(width) if width > 5 => Some(Issue::Unreadable),
            Self::Separated(width) if width > 4 => Some(Issue::Large),
            Self::Plain(_) | Self::Separated(_) => None,
        }
    }
}

fn decimal_issue(integer: &str, fraction: &str) -> Option<Issue> {
    if integer.ends_with('_') {
        return Some(Issue::Inconsistent);
    }
    let Ok(integer) = decimal_groups(integer.rsplit('_')) else {
        return Some(Issue::Inconsistent);
    };
    if let Some(issue) = integer.issue() {
        return Some(issue);
    }
    let Ok(fraction) = decimal_groups(fraction.split('_')) else {
        return Some(Issue::Inconsistent);
    };
    if let Some(issue) = fraction.issue() {
        return Some(issue);
    }
    let inconsistent = match (integer, fraction) {
        (Groups::Plain(_), Groups::Plain(_)) => false,
        (Groups::Plain(integer), Groups::Separated(fraction))
        | (Groups::Separated(fraction), Groups::Plain(integer)) => integer > fraction,
        (Groups::Separated(integer), Groups::Separated(fraction)) => integer != fraction,
    };
    inconsistent.then_some(Issue::Inconsistent)
}

enum InvalidGroups {
    Width,
}

fn decimal_groups<'a>(mut groups: impl Iterator<Item = &'a str>) -> Result<Groups, InvalidGroups> {
    let width = groups.next().map_or(0, str::len);
    let Some(mut last) = groups.next() else {
        return Ok(Groups::Plain(width));
    };
    if width == 0 {
        return Err(InvalidGroups::Width);
    }
    for next in groups {
        if last.len() != width {
            return Err(InvalidGroups::Width);
        }
        last = next;
    }
    if last.len() > width {
        return Err(InvalidGroups::Width);
    }
    Ok(Groups::Separated(width))
}

fn radix_issue(radix: Radix, digits: &str) -> Option<Issue> {
    if radix == Radix::Hexadecimal
        && digits.split('_').map(str::len).eq([8, 4, 4, 4, 12])
        && digits
            .bytes()
            .all(|byte| byte == b'_' || byte.is_ascii_hexdigit())
    {
        return None;
    }
    let mut groups = digits.rsplit('_');
    let width = groups.next()?.len();
    let Some(mut first) = groups.next() else {
        return (width > 5).then_some(Issue::Unreadable);
    };
    for group in groups {
        if first.len() != width {
            return Some(Issue::Unusual);
        }
        first = group;
    }
    if width == 0 || first.len() > width {
        return Some(Issue::Unusual);
    }
    (first.len() > 5).then_some(Issue::Unreadable)
}
