use ra_ap_syntax::{AstNode, SyntaxNode, TextRange, ast};
use whippy_candidate::Candidate;
use whippy_evidence::{Answer, Ask, Constant, Facts, Type, Want};

pub static LINT: whippy_levels::Lint<'static> = whippy_levels::Lint {
    name: "clippy::modulo_one",
    groups: &["clippy::correctness", "clippy::default"],
    default: whippy_levels::Level::Deny,
};

#[derive(Clone, Copy)]
pub struct Remainder {
    pub range: TextRange,
    left: TextRange,
    right: TextRange,
    divisor: Divisor,
}

#[derive(Clone, Copy)]
enum Divisor {
    PositiveLiteral,
    Known(Unit),
    Evaluate { range: TextRange, sign: Unit },
}

#[derive(Clone, Copy)]
enum Unit {
    Positive,
    Negative,
}

impl Remainder {
    #[must_use]
    pub fn lower(node: &SyntaxNode) -> Option<Self> {
        let expression = ast::BinExpr::cast(node.clone())?;
        if expression.op_kind()? != ast::BinaryOp::ArithOp(ast::ArithOp::Rem) {
            return None;
        }
        let right = expression.rhs()?;
        let right_range = right.syntax().text_range();
        let divisor = Divisor::lower(right)?;
        Some(Self {
            range: node
                .ancestors()
                .skip(1)
                .take_while(|parent| ast::ParenExpr::can_cast(parent.kind()))
                .last()
                .map_or_else(
                    || crate::code_range(node),
                    |outer| crate::code_range(&outer),
                ),
            left: expression.lhs()?.syntax().text_range(),
            right: right_range,
            divisor,
        })
    }

    pub fn asks(self) -> impl Iterator<Item = Ask> {
        self.operands().into_iter().chain(self.divisor.question())
    }

    fn operands(self) -> [Ask; 2] {
        [
            crate::ask(self.left, Want::Type),
            crate::ask(self.right, Want::Type),
        ]
    }

    #[must_use]
    pub fn check(self, facts: &Facts) -> Option<Candidate> {
        let [left, right] = self.operands();
        let Type::Integer(right_type) = facts.type_of(right.span)? else {
            return None;
        };
        let left_type = facts.type_of(left.span)?;
        let left_type = if let Type::Reference(inner) = left_type {
            inner.as_ref()
        } else {
            left_type
        };
        if !matches!(left_type, Type::Integer(name) if name == right_type) {
            return None;
        }
        let message = match self.divisor.unit(facts)? {
            Unit::Positive
                if matches!(self.divisor, Divisor::PositiveLiteral)
                    || right_type.starts_with('u') =>
            {
                "any number modulo 1 will be 0"
            },
            Unit::Negative if right_type.starts_with('i') => {
                "any number modulo -1 will panic/overflow or result in 0"
            },
            Unit::Positive | Unit::Negative => return None,
        };
        Some(Candidate {
            lint: &LINT,
            range: self.range,
            message,
        })
    }
}

impl Divisor {
    fn lower(mut expression: ast::Expr) -> Option<Self> {
        let mut sign = Unit::Positive;
        let mut compound = false;
        loop {
            #[expect(
                clippy::wildcard_enum_match_arm,
                reason = "Only explicit integer constant expression forms can establish a unit divisor"
            )]
            let next = match expression {
                ast::Expr::ParenExpr(paren) => paren.expr()?,
                ast::Expr::BlockExpr(block) if block.modifier().is_none() => {
                    compound = true;
                    let statements = block.stmt_list()?;
                    if statements.statements().next().is_some() {
                        return None;
                    }
                    statements.tail_expr()?
                },
                ast::Expr::Literal(literal) => {
                    let ast::LiteralKind::IntNumber(number) = literal.kind() else {
                        return None;
                    };
                    let divisor = if compound {
                        Self::Known(sign)
                    } else {
                        Self::PositiveLiteral
                    };
                    return (number.value() == Ok(1)).then_some(divisor);
                },
                ast::Expr::PathExpr(_) => {
                    return Some(Self::Evaluate {
                        range: expression.syntax().text_range(),
                        sign,
                    });
                },
                ast::Expr::PrefixExpr(prefix) if prefix.op_kind() == Some(ast::UnaryOp::Neg) => {
                    compound = true;
                    sign = Unit::Negative.apply(sign);
                    prefix.expr()?
                },
                ast::Expr::BinExpr(ref binary)
                    if matches!(binary.op_kind(), Some(ast::BinaryOp::ArithOp(_))) =>
                {
                    return Some(Self::Evaluate {
                        range: expression.syntax().text_range(),
                        sign,
                    });
                },
                _ => return None,
            };
            expression = next;
        }
    }

    fn question(self) -> Option<Ask> {
        match self {
            Self::PositiveLiteral | Self::Known(_) => None,
            Self::Evaluate { range, .. } => Some(crate::ask(range, Want::DirectConstant)),
        }
    }

    fn unit(self, facts: &Facts) -> Option<Unit> {
        let sign = match self {
            Self::PositiveLiteral => return Some(Unit::Positive),
            Self::Known(unit) => return Some(unit),
            Self::Evaluate { sign, .. } => sign,
        };
        let question = self.question()?;
        let Answer::Constant(Constant::Integer(value)) =
            facts.answer(question.span, question.want)?
        else {
            return None;
        };
        match value {
            1 => Some(sign),
            -1 => Some(Unit::Negative.apply(sign)),
            _ => None,
        }
    }
}

impl Unit {
    fn apply(self, operand: Self) -> Self {
        match (self, operand) {
            (Self::Positive, unit) => unit,
            (Self::Negative, Self::Positive) => Self::Negative,
            (Self::Negative, Self::Negative) => Self::Positive,
        }
    }
}

#[cfg(test)]
#[path = "tests/modulo_one.rs"]
mod tests;
