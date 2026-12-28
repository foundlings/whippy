use crate::float_literal::{Precision, Spelling};
use std::num::ParseFloatError;
use ra_ap_syntax::TextRange;
use whippy_candidate::Candidate;
use whippy_levels::{Level, Lint};

const LINT: Lint<'static> = Lint {
    name: "clippy::approx_constant",
    groups: &["clippy::correctness", "clippy::default"],
    default: Level::Deny,
};

struct Constant {
    value: f64,
    places: usize,
    stable_since: Option<(u32, u32)>,
    messages: [&'static str; 3],
}

macro_rules! constant {
    ($name:ident, $places:literal) => {
        constant!($name, $places; None)
    };
    ($name:ident, $places:literal, $minor:literal) => {
        constant!($name, $places; Some((1, $minor)))
    };
    ($name:ident, $places:literal; $version:expr) => {
        Constant {
            stable_since: $version,
            value: std::f64::consts::$name,
            places: $places,
            messages: [
                concat!(
                    "approximate value of `f{32, 64}::consts::",
                    stringify!($name),
                    "` found"
                ),
                concat!(
                    "approximate value of `f32::consts::",
                    stringify!($name),
                    "` found"
                ),
                concat!(
                    "approximate value of `f64::consts::",
                    stringify!($name),
                    "` found"
                ),
            ],
        }
    };
}

const CONSTANTS: &[Constant] = &[
    constant!(E, 3),
    constant!(FRAC_1_PI, 3),
    constant!(FRAC_1_SQRT_2, 4),
    constant!(FRAC_2_PI, 4),
    constant!(FRAC_2_SQRT_PI, 4),
    constant!(FRAC_PI_2, 4),
    constant!(FRAC_PI_3, 4),
    constant!(FRAC_PI_4, 4),
    constant!(FRAC_PI_6, 4),
    constant!(FRAC_PI_8, 4),
    constant!(LN_10, 4),
    constant!(LN_2, 4),
    constant!(LOG10_E, 4),
    constant!(LOG2_E, 4),
    constant!(LOG2_10, 4, 43),
    constant!(LOG10_2, 4, 43),
    constant!(PI, 2),
    constant!(SQRT_2, 4),
    constant!(TAU, 2, 47),
    constant!(EULER_GAMMA, 4, 94),
    constant!(GOLDEN_RATIO, 4, 94),
];

pub(crate) fn check(
    spelling: &Spelling<'_>,
    width: Option<Precision>,
    range: TextRange,
    supports_version: impl FnOnce((u32, u32)) -> bool,
) -> Result<Option<Candidate>, ParseFloatError> {
    let value = spelling.text.parse::<f64>()?;
    Ok(matching_constant(spelling, value)
        .filter(|constant| constant.stable_since.is_none_or(supports_version))
        .map(|constant| {
            let [inferred, single, double] = constant.messages;
            Candidate {
                lint: &LINT,
                range,
                message: match width {
                    None => inferred,
                    Some(Precision::Single) => single,
                    Some(Precision::Double) => double,
                },
            }
        }))
}

fn matching_constant(spelling: &Spelling<'_>, value: f64) -> Option<&'static Constant> {
    if !(0.3_f64..6.3_f64).contains(&value) {
        return None;
    }
    let fractional = spelling
        .mantissa
        .split_once('.')
        .map_or(0, |(_, part)| part.len());
    let places = decimal_places(fractional, spelling.exponent)?;
    let canonical = value.to_string();
    CONSTANTS.iter().find(|constant| {
        places >= constant.places
            && (value - constant.value).abs() < 0.01_f64
            && (value == constant.value
                || truncated(&canonical, constant)
                || (places <= 17
                    && format!("{:.*}", places, constant.value) == format!("{value:.places$}")))
    })
}

fn truncated(canonical: &str, constant: &Constant) -> bool {
    let digits = constant.value.to_string();
    if !digits.starts_with(canonical) {
        return false;
    }
    let Some(point) = digits.find('.') else {
        return false;
    };
    let minimum = point.saturating_add(1).saturating_add(constant.places);
    canonical.len() >= minimum
        || digits
            .get(canonical.len()..minimum)
            .is_some_and(|part| part.bytes().all(|digit| digit == b'0'))
}

/// The exponent shifts the decimal point of the written mantissa.
fn decimal_places(fractional: usize, exponent: Option<&str>) -> Option<usize> {
    let Some(exponent) = exponent else {
        return Some(fractional);
    };
    let negative = exponent.starts_with('-');
    let magnitude =
        exponent
            .trim_start_matches(['+', '-'])
            .bytes()
            .try_fold(0_usize, |value, digit| {
                value
                    .checked_mul(10)?
                    .checked_add(usize::from(digit.checked_sub(b'0')?))
            })?;
    if negative {
        fractional.checked_add(magnitude)
    } else {
        fractional.checked_sub(magnitude)
    }
}

#[cfg(test)]
#[path = "tests/approx_constant.rs"]
mod tests;
