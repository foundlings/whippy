use crate::operator_site::reverse;
use crate::operator_value::{Extreme, Integer, IntegerType, Value, Width, read_type};
use ra_ap_syntax::{
    AstNode, TextRange,
    ast::{CmpOp, Expr, Ordering},
};
use std::cmp::Ordering as Relative;
use whippy_candidate::Candidate;
use whippy_evidence::{Ask, Facts, Want};
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::invalid_upcast_comparisons",
    groups: &["clippy::pedantic"],
    default: Level::Allow,
};

pub struct Comparison {
    pub(crate) range: TextRange,
    input: TextRange,
    cast: TextRange,
    limit: TextRange,
    value: Value,
    operation: CmpOp,
}

impl Comparison {
    pub(crate) fn lower(lhs: &Expr, rhs: &Expr, op: CmpOp, range: TextRange) -> Option<Self> {
        Self::from_operands(lhs, rhs, op, range)
            .or_else(|| Self::from_operands(rhs, lhs, reverse(op), range))
    }

    fn from_operands(
        cast: &Expr,
        constant: &Expr,
        operation: CmpOp,
        range: TextRange,
    ) -> Option<Self> {
        let Expr::CastExpr(widening) = cast else {
            return None;
        };
        let input = widening.expr()?;
        if input
            .syntax()
            .descendants()
            .any(|node| ra_ap_syntax::ast::MacroExpr::can_cast(node.kind()))
        {
            return None;
        }
        Some(Self {
            range,
            input: input.syntax().text_range(),
            cast: cast.syntax().text_range(),
            limit: constant.syntax().text_range(),
            value: Value::with_names(constant)?,
            operation,
        })
    }

    pub(crate) fn asks(&self) -> Vec<Ask> {
        let mut asks = vec![
            crate::ask(self.input, Want::Type),
            crate::ask(self.cast, Want::Type),
            crate::ask(self.limit, Want::Type),
        ];
        self.value.asks(&mut asks);
        asks
    }

    pub(crate) fn check(&self, facts: &Facts) -> Option<Candidate> {
        let source = IntegerType::from_type(read_type(facts, self.input)?)?;
        let cast = read_type(facts, self.cast)?;
        if cast != read_type(facts, self.limit)? {
            return None;
        }
        let target = IntegerType::from_type(cast)?;
        let [minimum, maximum] = widened_bounds(source, target)?;
        let value = self.value.integer(target, facts)?;
        let low = minimum.compare(value)?;
        let high = maximum.compare(value)?;
        let always = match self.operation {
            CmpOp::Eq { negated } => (low.is_gt() || high.is_lt()).then_some(negated)?,
            CmpOp::Ord { ordering, strict } => {
                let compare = |relation: Relative| {
                    if relation.is_eq() {
                        !strict
                    } else {
                        matches!(
                            (ordering, relation),
                            (Ordering::Less, Relative::Less)
                                | (Ordering::Greater, Relative::Greater)
                        )
                    }
                };
                let outcome = compare(low);
                (outcome == compare(high)).then_some(outcome)?
            },
        };
        Some(Candidate {
            lint: &LINT,
            range: self.range,
            message: if always {
                "the original integer bounds make this comparison always true"
            } else {
                "the original integer bounds make this comparison always false"
            },
        })
    }
}

fn widened_bounds(source: IntegerType, target: IntegerType) -> Option<[Integer; 2]> {
    use IntegerType::{Signed, Unsigned};
    use Width::Fixed;
    let [low, high] = [
        source.extreme(Extreme::Minimum)?,
        source.extreme(Extreme::Maximum)?,
    ];
    match (source, target) {
        (Signed(Fixed(from)), Signed(Fixed(to))) | (Unsigned(Fixed(from)), Unsigned(Fixed(to)))
            if from < to =>
        {
            Some([low, high])
        },
        (Unsigned(Fixed(from)), Signed(Fixed(to))) if from < to => {
            let Integer::Unsigned(high) = high else {
                return None;
            };
            Some([
                Integer::Signed(0),
                Integer::Signed(i128::try_from(high).ok()?),
            ])
        },
        _ => None,
    }
}
