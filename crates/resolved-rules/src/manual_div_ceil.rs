use ra_ap_syntax::{
    AstNode, TextRange,
    ast::{self, ArithOp, BinaryOp, Expr},
};
use whippy_candidate::Candidate;
use whippy_evidence::{Ask, Facts, Type, Want};
use whippy_levels::{Level, Lint};

use crate::operator_site::location;
use crate::operator_value::{literal_integer, strip};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::manual_div_ceil",
    groups: &["clippy::all", "clippy::default", "clippy::complexity"],
    default: Level::Warn,
};

pub struct Site {
    pub range: TextRange,
    dividend: TextRange,
    divisor: TextRange,
    integer_roundings_feature: bool,
}

impl Site {
    #[must_use]
    pub fn lower(binary: &ast::BinExpr) -> Option<Self> {
        if binary.op_kind()? != BinaryOp::ArithOp(ArithOp::Div) {
            return None;
        }
        let divisor = strip(binary.rhs()?)?;
        let (denominator, denominator_suffix) = literal_integer(divisor.clone())?;
        if denominator == 0 {
            return None;
        }
        let numerator = strip(binary.lhs()?)?;
        let Expr::BinExpr(adjustment) = numerator.clone() else {
            return None;
        };
        let operation = adjustment.op_kind()?;
        #[expect(
            clippy::wildcard_enum_match_arm,
            reason = "Only adjustment by addition or subtraction is supported"
        )]
        let base = match operation {
            BinaryOp::ArithOp(ArithOp::Add) => {
                let left = strip(adjustment.lhs()?)?;
                let right = strip(adjustment.rhs()?)?;
                if is_one_less(&right, denominator, denominator_suffix) {
                    left
                } else if is_one_less(&left, denominator, denominator_suffix) {
                    right
                } else {
                    return None;
                }
            },
            BinaryOp::ArithOp(ArithOp::Sub) => {
                let Expr::BinExpr(add) = strip(adjustment.lhs()?)? else {
                    return None;
                };
                if literal_integer(strip(adjustment.rhs()?)?)?.0 != 1 {
                    return None;
                }
                if add.op_kind()? != BinaryOp::ArithOp(ArithOp::Add) {
                    return None;
                }
                let add_left = strip(add.lhs()?)?;
                let add_right = strip(add.rhs()?)?;
                if same_literal(&add_right, &divisor) {
                    add_left
                } else if same_literal(&add_left, &divisor) {
                    add_right
                } else {
                    return None;
                }
            },
            _ => return None,
        };
        Some(Self {
            range: location(binary.syntax()),
            dividend: base.syntax().text_range(),
            divisor: divisor.syntax().text_range(),
            integer_roundings_feature: crate::operator_site::crate_has_feature(
                binary.syntax(),
                "int_roundings",
            ),
        })
    }

    #[must_use]
    pub fn asks(&self) -> Vec<Ask> {
        [self.dividend, self.divisor]
            .into_iter()
            .map(|range| crate::ask(range, Want::Type))
            .collect()
    }

    #[must_use]
    pub fn check(&self, facts: &Facts) -> Option<Candidate> {
        let dividend = facts.type_of(crate::ask(self.dividend, Want::Type).span)?;
        let divisor = facts.type_of(crate::ask(self.divisor, Want::Type).span)?;
        if dividend != divisor || !matches!(dividend, Type::Integer(_)) {
            return None;
        }
        if matches!(dividend, Type::Integer(name) if name.starts_with('i'))
            && !self.integer_roundings_feature
        {
            return None;
        }
        Some(Candidate {
            lint: &LINT,
            range: self.range,
            message: "manual implementation of `div_ceil`",
        })
    }
}

fn same_literal(left: &Expr, right: &Expr) -> bool {
    literal_integer(left.clone()) == literal_integer(right.clone())
}
fn is_one_less(expr: &Expr, denominator: u128, suffix: bool) -> bool {
    if literal_integer(expr.clone()).is_some_and(|(value, written_suffix)| {
        value.checked_add(1) == Some(denominator) && written_suffix == suffix
    }) {
        return true;
    }
    let Expr::BinExpr(subtraction) = expr else {
        return false;
    };
    subtraction.op_kind() == Some(BinaryOp::ArithOp(ArithOp::Sub))
        && subtraction
            .rhs()
            .and_then(literal_integer)
            .is_some_and(|(n, _)| n == 1)
        && subtraction
            .lhs()
            .and_then(strip)
            .and_then(literal_integer)
            .is_some_and(|(n, current_suffix)| n == denominator && current_suffix == suffix)
}

#[cfg(test)]
#[path = "tests/manual_div_ceil.rs"]
mod tests;
