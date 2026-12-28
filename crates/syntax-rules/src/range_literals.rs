use std::cmp::Reverse;

use ra_ap_syntax::{
    AstToken,
    ast::{self, Expr, LiteralKind},
};

/// Keep signed and unsigned integer bounds ordered without narrowing u128.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum Integer {
    Negative(Reverse<u128>),
    Nonnegative(u128),
}

impl Integer {
    pub(crate) fn from_magnitude(magnitude: u128, negative: bool) -> Self {
        if negative && magnitude != 0 {
            Self::Negative(Reverse(magnitude))
        } else {
            Self::Nonnegative(magnitude)
        }
    }

    pub(crate) fn predecessor(self) -> Option<Self> {
        Some(match self {
            Self::Negative(Reverse(value)) => Self::Negative(Reverse(value.checked_add(1)?)),
            Self::Nonnegative(0) => Self::Negative(Reverse(1)),
            Self::Nonnegative(value) => Self::Nonnegative(value.checked_sub(1)?),
        })
    }

    pub(crate) fn successor(self) -> Option<Self> {
        Some(match self {
            Self::Negative(Reverse(value)) => Self::from_magnitude(value.checked_sub(1)?, true),
            Self::Nonnegative(value) => Self::Nonnegative(value.checked_add(1)?),
        })
    }
}

pub(crate) fn unparen(mut expr: Expr) -> Option<Expr> {
    while let Expr::ParenExpr(paren) = expr {
        expr = paren.expr()?;
    }
    Some(expr)
}

/// Evaluate representable integer magnitudes without a fit assumption.
pub(crate) fn magnitude(number: &ast::IntNumber) -> Option<u128> {
    let (_, digits, _) = number.split_into_parts();
    let radix = match number.radix() {
        ast::Radix::Binary => 2,
        ast::Radix::Octal => 8,
        ast::Radix::Decimal => 10,
        ast::Radix::Hexadecimal => 16,
    };
    let mut digits = digits.chars().filter(|digit| *digit != '_');
    let first = digits.next()?.to_digit(radix)?;
    digits.try_fold(u128::from(first), |value, digit| {
        value
            .checked_mul(u128::from(radix))?
            .checked_add(u128::from(digit.to_digit(radix)?))
    })
}

pub(crate) fn integer(expr: &Expr) -> Option<Integer> {
    let (kind, negative) = if let Expr::Literal(literal) = expr {
        (literal.kind(), false)
    } else if let Expr::PrefixExpr(prefix) = expr
        && prefix.op_kind()? == ast::UnaryOp::Neg
    {
        let Expr::Literal(literal) = unparen(prefix.expr()?)? else {
            return None;
        };
        (literal.kind(), true)
    } else {
        return None;
    };
    match kind {
        LiteralKind::IntNumber(number) => {
            Some(Integer::from_magnitude(magnitude(&number)?, negative))
        },
        LiteralKind::Byte(byte) => {
            if negative {
                return None;
            }
            let spelling = byte.text().strip_prefix("b'")?.strip_suffix('\'')?;
            let [value] = spelling.as_bytes() else {
                return None;
            };
            Some(Integer::Nonnegative(u128::from(*value)))
        },
        LiteralKind::String(_)
        | LiteralKind::ByteString(_)
        | LiteralKind::CString(_)
        | LiteralKind::FloatNumber(_)
        | LiteralKind::Char(_)
        | LiteralKind::Bool(_) => None,
    }
}
