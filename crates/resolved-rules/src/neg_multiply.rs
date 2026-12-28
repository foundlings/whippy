use ra_ap_syntax::{
    TextRange,
    ast::{Expr, LiteralKind, UnaryOp},
};
use whippy_candidate::Candidate;
use whippy_evidence::Type;
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::neg_multiply",
    groups: &["clippy::all", "clippy::default", "clippy::style"],
    default: Level::Warn,
};

pub(crate) fn has_negated_unit(left: &Expr, right: &Expr) -> bool {
    (negative_one(left) && !matches!(right, Expr::PrefixExpr(_)))
        || (negative_one(right) && !matches!(left, Expr::PrefixExpr(_)))
}

pub(crate) fn check(range: TextRange, left: &Type, right: &Type) -> Option<Candidate> {
    (left == right && matches!(left, Type::Integer(_) | Type::Float(_))).then_some(Candidate {
        lint: &LINT,
        range,
        message: "this multiplication by -1 can be written more succinctly",
    })
}

fn negative_one(expr: &Expr) -> bool {
    let Expr::PrefixExpr(prefix) = expr else {
        return false;
    };
    let Some(Expr::Literal(literal)) = prefix.expr().and_then(crate::operator_value::strip) else {
        return false;
    };
    prefix.op_kind() == Some(UnaryOp::Neg) && {
        #[expect(
            clippy::wildcard_enum_match_arm,
            reason = "Only numeric literals can be negative units"
        )]
        match literal.kind() {
            LiteralKind::IntNumber(number) => number.value() == Ok(1),
            LiteralKind::FloatNumber(number) => {
                let (digits, _) = number.split_into_parts();
                digits.replace('_', "").parse::<f64>() == Ok(1.0)
            },
            _ => false,
        }
    }
}

#[cfg(test)]
#[path = "tests/neg_multiply.rs"]
mod tests;
