use crate::{approx_constant, ask, excessive_precision, lossy_float_literal};
use std::num::ParseFloatError;
use ra_ap_syntax::{AstNode, AstToken, SyntaxNode, TextRange, ast};
use whippy_candidate::Candidate;
use whippy_evidence::{Ask, Facts, Reason, Type, Want};
use whippy_levels::Lint;

#[derive(Clone, Copy)]
pub(crate) enum Precision {
    Single,
    Double,
}

impl Precision {
    /// Decimal digits that round-trip through this width for every value.
    pub(crate) fn guaranteed_digits(self) -> usize {
        match self {
            Self::Single => 6,
            Self::Double => 15,
        }
    }
}

pub(crate) struct Spelling<'a> {
    pub(crate) text: &'a str,
    pub(crate) mantissa: &'a str,
    pub(crate) exponent: Option<&'a str>,
}

impl<'a> Spelling<'a> {
    pub(crate) fn new(text: &'a str) -> Self {
        let (mantissa, exponent) = text
            .split_once(['e', 'E'])
            .map_or((text, None), |(m, e)| (m, Some(e)));
        Self {
            text,
            mantissa,
            exponent,
        }
    }

    pub(crate) fn digits(&self) -> usize {
        self.mantissa
            .bytes()
            .filter(u8::is_ascii_digit)
            .skip_while(|byte| *byte == b'0')
            .count()
    }
}

/// One normalized reading of a literal at a chosen floating-point width.
pub(crate) enum Rounded {
    Integral(String),
    Fractional(String),
}

impl Rounded {
    pub(crate) fn read(
        spelling: &Spelling<'_>,
        precision: Precision,
    ) -> Result<Option<Self>, ParseFloatError> {
        macro_rules! round {
            ($type:ty, $zero:expr) => {{
                let value = spelling.text.parse::<$type>()?;
                value.is_finite().then(|| {
                    let shortest = if spelling.exponent.is_some() {
                        format!("{value:e}")
                    } else {
                        value.to_string()
                    };
                    if value.fract() == $zero {
                        Self::Integral(shortest)
                    } else {
                        Self::Fractional(shortest)
                    }
                })
            }};
        }
        Ok(match precision {
            Precision::Single => round!(f32, 0.0_f32),
            Precision::Double => round!(f64, 0.0_f64),
        })
    }
}

#[derive(Clone, Copy)]
enum Issue {
    Excessive,
    Lossy,
}

impl Issue {
    fn lint(self) -> &'static Lint<'static> {
        match self {
            Self::Excessive => &excessive_precision::LINT,
            Self::Lossy => &lossy_float_literal::LINT,
        }
    }

    fn candidate(self, range: TextRange) -> Candidate {
        match self {
            Self::Excessive => excessive_precision::candidate(range),
            Self::Lossy => lossy_float_literal::candidate(range),
        }
    }
}

/// An unsuffixed literal whose spelling is suspect for at least one width.
#[derive(Clone, Copy)]
pub struct Inferred {
    pub range: TextRange,
    single: Option<Issue>,
    double: Option<Issue>,
}

impl Inferred {
    pub fn lints(self) -> impl Iterator<Item = &'static Lint<'static>> {
        [self.single, self.double]
            .into_iter()
            .flatten()
            .map(Issue::lint)
    }

    #[must_use]
    pub fn ask(self) -> Ask {
        ask(self.range, Want::Type)
    }

    #[must_use]
    pub fn check(self, facts: &Facts) -> Option<Candidate> {
        let Type::Float(width) = facts.type_of(self.ask().span)? else {
            return None;
        };
        let issue = match width.as_str() {
            "f32" => self.single,
            "f64" => self.double,
            _unsupported => None,
        }?;
        Some(issue.candidate(self.range))
    }
}

pub fn check(
    node: &SyntaxNode,
    candidates: &mut Vec<Candidate>,
    supports_version: impl FnOnce((u32, u32)) -> bool,
) -> Result<Option<Inferred>, Reason> {
    let Some(literal) = ast::Literal::cast(node.clone()) else {
        return Ok(None);
    };
    // The report has one portable reason for bad Rust numeric spellings.
    check_literal(&literal, candidates, supports_version)
        .map_err(|_invalid_decimal| Reason::InvalidLiteral)
}

fn check_literal(
    literal: &ast::Literal,
    candidates: &mut Vec<Candidate>,
    supports_version: impl FnOnce((u32, u32)) -> bool,
) -> Result<Option<Inferred>, ParseFloatError> {
    let (text, suffix, range) = match literal.kind() {
        ast::LiteralKind::FloatNumber(number) => {
            let (text, suffix) = number.split_into_parts();
            (
                text.replace('_', ""),
                suffix.to_owned(),
                number.syntax().text_range(),
            )
        },
        ast::LiteralKind::IntNumber(number) if number.radix() == ast::Radix::Decimal => {
            let (_, text, suffix) = number.split_into_parts();
            if !matches!(suffix, "f32" | "f64") {
                return Ok(None);
            }
            (
                text.replace('_', ""),
                suffix.to_owned(),
                number.syntax().text_range(),
            )
        },
        ast::LiteralKind::IntNumber(_)
        | ast::LiteralKind::String(_)
        | ast::LiteralKind::ByteString(_)
        | ast::LiteralKind::CString(_)
        | ast::LiteralKind::Char(_)
        | ast::LiteralKind::Byte(_)
        | ast::LiteralKind::Bool(_) => return Ok(None),
    };
    let spelling = Spelling::new(&text);
    let width = match suffix.as_str() {
        "" => None,
        "f32" => Some(Precision::Single),
        "f64" => Some(Precision::Double),
        _unsupported => return Ok(None),
    };

    candidates.extend(approx_constant::check(
        &spelling,
        width,
        range,
        supports_version,
    )?);

    // Short spellings cannot exceed either width or reach its integer spacing.
    if spelling.digits() <= Precision::Single.guaranteed_digits()
        && spelling.exponent.is_none()
        && !matches!(spelling.text.as_bytes(), [b'0', b'0'..=b'9', ..])
    {
        return Ok(None);
    }

    let issue = |precision| -> Result<Option<Issue>, ParseFloatError> {
        let Some(rounded) = Rounded::read(&spelling, precision)? else {
            return Ok(None);
        };
        if lossy_float_literal::check(&spelling, &rounded) {
            return Ok(Some(Issue::Lossy));
        }
        Ok((excessive_precision::check(&spelling, &rounded, precision)
            && (spelling.digits() < excessive_precision::DEFAULT_CONST_DIGITS
                || !in_constant_item(literal.syntax())))
        .then_some(Issue::Excessive))
    };
    if let Some(width) = width {
        candidates.extend(issue(width)?.map(|issue| issue.candidate(range)));
        return Ok(None);
    }
    let single = issue(Precision::Single)?;
    let double = issue(Precision::Double)?;
    Ok((single.is_some() || double.is_some()).then_some(Inferred {
        range,
        single,
        double,
    }))
}

fn in_constant_item(node: &SyntaxNode) -> bool {
    node.ancestors()
        .skip(1)
        .find(|parent| ast::Item::can_cast(parent.kind()))
        .is_some_and(|parent| {
            ast::Const::can_cast(parent.kind()) || ast::Static::can_cast(parent.kind())
        })
}
