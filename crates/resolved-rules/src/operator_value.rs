//! Scalar evidence for directly written operators.
use std::cmp::Ordering;

use ra_ap_syntax::{
    AstNode, TextRange,
    ast::{self, ArithOp, BinaryOp, Expr, HasArgList, LiteralKind, UnaryOp},
};
use whippy_evidence::{Answer, Ask, Constant, Facts, Type, Want};

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Extreme {
    Minimum,
    Maximum,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum IntegerType {
    Signed(Width),
    Unsigned(Width),
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Width {
    Fixed(u32),
    Pointer,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Integer {
    Signed(i128),
    Unsigned(u128),
}

impl Integer {
    pub fn magnitude(self) -> u128 {
        match self {
            Self::Signed(n) => n.unsigned_abs(),
            Self::Unsigned(n) => n,
        }
    }

    pub fn zero(self) -> bool {
        self.magnitude() == 0
    }

    pub fn one(self) -> bool {
        matches!(self, Self::Signed(1) | Self::Unsigned(1))
    }

    pub fn compare(self, other: Self) -> Option<Ordering> {
        match (self, other) {
            (Self::Signed(left), Self::Signed(right)) => Some(left.cmp(&right)),
            (Self::Unsigned(left), Self::Unsigned(right)) => Some(left.cmp(&right)),
            (Self::Signed(_), Self::Unsigned(_)) | (Self::Unsigned(_), Self::Signed(_)) => None,
        }
    }
}

impl IntegerType {
    pub fn from_type(ty: &Type) -> Option<Self> {
        let Type::Integer(name) = ty else {
            return None;
        };
        use Width::{Fixed, Pointer};
        Some(match name.as_str() {
            "i8" => Self::Signed(Fixed(8)),
            "i16" => Self::Signed(Fixed(16)),
            "i32" => Self::Signed(Fixed(32)),
            "i64" => Self::Signed(Fixed(64)),
            "i128" => Self::Signed(Fixed(128)),
            "isize" => Self::Signed(Pointer),
            "u8" => Self::Unsigned(Fixed(8)),
            "u16" => Self::Unsigned(Fixed(16)),
            "u32" => Self::Unsigned(Fixed(32)),
            "u64" => Self::Unsigned(Fixed(64)),
            "u128" => Self::Unsigned(Fixed(128)),
            "usize" => Self::Unsigned(Pointer),
            _ => return None,
        })
    }

    pub fn extreme(self, bound: Extreme) -> Option<Integer> {
        match (self, bound) {
            (Self::Signed(Width::Fixed(bits)), Extreme::Minimum) => i128::MIN
                .checked_shr(128u32.checked_sub(bits)?)
                .map(Integer::Signed),
            (Self::Signed(Width::Fixed(bits)), Extreme::Maximum) => i128::MAX
                .checked_shr(128u32.checked_sub(bits)?)
                .map(Integer::Signed),
            (Self::Unsigned(_), Extreme::Minimum) => Some(Integer::Unsigned(0)),
            (Self::Unsigned(Width::Fixed(bits)), Extreme::Maximum) => u128::MAX
                .checked_shr(128u32.checked_sub(bits)?)
                .map(Integer::Unsigned),
            (Self::Signed(Width::Pointer), _) | (Self::Unsigned(Width::Pointer), _) => None,
        }
    }

    pub fn contains(self, value: Integer) -> bool {
        // Use the range common to supported pointer widths for arithmetic proofs.
        let guaranteed_width = |width| match width {
            Width::Pointer => Width::Fixed(16),
            Width::Fixed(bits) => Width::Fixed(bits),
        };
        let fixed = match self {
            Self::Signed(width) => Self::Signed(guaranteed_width(width)),
            Self::Unsigned(width) => Self::Unsigned(guaranteed_width(width)),
        };
        fixed
            .extreme(Extreme::Minimum)
            .and_then(|min| value.compare(min))
            .is_some_and(Ordering::is_ge)
            && fixed
                .extreme(Extreme::Maximum)
                .and_then(|max| value.compare(max))
                .is_some_and(Ordering::is_le)
    }

    fn interpret_signed(self, value: i128) -> Option<Integer> {
        let value = match self {
            Self::Signed(_) => Integer::Signed(value),
            Self::Unsigned(_) => Integer::Unsigned(u128::try_from(value).ok()?),
        };
        self.contains(value).then_some(value)
    }
}

#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub(crate) enum LiteralSign {
    Positive,
    Negative,
}

pub(crate) enum Value {
    IntegerLiteral {
        magnitude: u128,
        sign: LiteralSign,
    },
    FloatLiteral(f64),
    Boolean(bool),
    BuiltinBoundary {
        range: TextRange,
        extreme: Extreme,
    },
    Named(TextRange),
    Negated(Box<Self>),
    Not(Box<Self>),
    Calculated {
        op: ArithOp,
        lhs: Box<Self>,
        rhs: Box<Self>,
    },
}

impl Value {
    pub fn local(expr: &Expr) -> Option<Self> {
        Self::lower(expr, 8, false)
    }

    pub fn with_names(expr: &Expr) -> Option<Self> {
        Self::lower(expr, 8, true)
    }

    fn lower(expr: &Expr, remaining: u8, named: bool) -> Option<Self> {
        let next = remaining.checked_sub(1)?;
        #[expect(
            clippy::wildcard_enum_match_arm,
            reason = "Only direct constant forms have a proof"
        )]
        match expr {
            Expr::ParenExpr(paren) => Self::lower(&paren.expr()?, next, named),
            Expr::RefExpr(reference) if reference.mut_token().is_none() => {
                Self::lower(&reference.expr()?, next, named)
            },
            Expr::BlockExpr(block) if block.modifier().is_none() => {
                Self::lower(&tail(block)?, next, named)
            },
            Expr::Literal(literal) => match literal.kind() {
                LiteralKind::IntNumber(number) => Some(Self::IntegerLiteral {
                    magnitude: number.value().ok()?,
                    sign: LiteralSign::Positive,
                }),
                LiteralKind::FloatNumber(number) => {
                    let (digits, _) = number.split_into_parts();
                    Some(Self::FloatLiteral(
                        digits.replace('_', "").parse::<f64>().ok()?,
                    ))
                },
                LiteralKind::Bool(value) => Some(Self::Boolean(value)),
                _ => None,
            },
            Expr::PrefixExpr(prefix) => {
                let value = Self::lower(&prefix.expr()?, next, named)?;
                match (prefix.op_kind()?, value) {
                    (
                        UnaryOp::Neg,
                        Self::IntegerLiteral {
                            magnitude,
                            sign: LiteralSign::Positive,
                        },
                    ) => Some(Self::IntegerLiteral {
                        magnitude,
                        sign: LiteralSign::Negative,
                    }),
                    (UnaryOp::Neg, value) => Some(Self::Negated(Box::new(value))),
                    (UnaryOp::Not, value) => Some(Self::Not(Box::new(value))),
                    (UnaryOp::Deref, _) => None,
                }
            },
            Expr::BinExpr(bin) => {
                let BinaryOp::ArithOp(op) = bin.op_kind()? else {
                    return None;
                };
                if matches!(op, ArithOp::Shl | ArithOp::Shr) {
                    return None;
                }
                Some(Self::Calculated {
                    op,
                    lhs: Box::new(Self::lower(&bin.lhs()?, next, named)?),
                    rhs: Box::new(Self::lower(&bin.rhs()?, next, named)?),
                })
            },
            Expr::PathExpr(path) => {
                let name = path.path()?.segment()?.name_ref()?;
                let range = expr.syntax().text_range();
                let path = path.path()?;
                if path.qualifier().is_none() {
                    return named.then_some(Self::Named(range));
                }
                match name.text() {
                    "MIN" => Some(Self::BuiltinBoundary {
                        range,
                        extreme: Extreme::Minimum,
                    }),
                    "MAX" => Some(Self::BuiltinBoundary {
                        range,
                        extreme: Extreme::Maximum,
                    }),
                    _ if named => Some(Self::Named(range)),
                    _ => None,
                }
            },
            Expr::CallExpr(call) if call.arg_list()?.args().next().is_none() => {
                let Expr::PathExpr(path) = call.expr()? else {
                    return None;
                };
                let name = path.path()?.segment()?.name_ref()?;
                let extreme = match name.text() {
                    "min_value" => Extreme::Minimum,
                    "max_value" => Extreme::Maximum,
                    _ => return None,
                };
                Some(Self::BuiltinBoundary {
                    range: expr.syntax().text_range(),
                    extreme,
                })
            },
            _ => None,
        }
    }

    pub fn asks(&self, questions: &mut Vec<Ask>) {
        match self {
            Self::BuiltinBoundary { range, .. } => {
                questions.push(crate::ask(*range, Want::IntegerBoundary));
            },
            Self::Named(range) => questions.push(crate::ask(*range, Want::DirectConstant)),
            Self::Negated(value) | Self::Not(value) => value.asks(questions),
            Self::Calculated { lhs, rhs, .. } => {
                lhs.asks(questions);
                rhs.asks(questions);
            },
            Self::IntegerLiteral { .. } | Self::FloatLiteral(_) | Self::Boolean(_) => {},
        }
    }

    pub fn known_boundary(&self, facts: &Facts) -> Option<Extreme> {
        let Self::BuiltinBoundary { range, extreme } = self else {
            return None;
        };
        let span = crate::ask(*range, Want::IntegerBoundary).span;
        matches!(
            facts.answer(span, Want::IntegerBoundary),
            Some(Answer::Holds(true))
        )
        .then_some(*extreme)
    }

    pub fn integer(&self, ty: IntegerType, facts: &Facts) -> Option<Integer> {
        let value = match self {
            Self::IntegerLiteral { magnitude, sign } => match (ty, sign) {
                (IntegerType::Signed(_), LiteralSign::Positive) => {
                    Integer::Signed(i128::try_from(*magnitude).ok()?)
                },
                (IntegerType::Signed(_), LiteralSign::Negative) if *magnitude == 1 << 127_u32 => {
                    Integer::Signed(i128::MIN)
                },
                (IntegerType::Signed(_), LiteralSign::Negative) => {
                    Integer::Signed(i128::try_from(*magnitude).ok()?.checked_neg()?)
                },
                (IntegerType::Unsigned(_), LiteralSign::Positive) => Integer::Unsigned(*magnitude),
                (IntegerType::Unsigned(_), LiteralSign::Negative) => return None,
            },
            Self::BuiltinBoundary { .. } => return ty.extreme(self.known_boundary(facts)?),
            Self::Named(range) => {
                let question = crate::ask(*range, Want::DirectConstant);
                let Answer::Constant(Constant::Integer(value)) =
                    facts.answer(question.span, question.want)?
                else {
                    return None;
                };
                return ty.interpret_signed(*value);
            },
            Self::Negated(value) => {
                let Integer::Signed(value) = value.integer(ty, facts)? else {
                    return None;
                };
                Integer::Signed(value.checked_neg()?)
            },
            Self::Not(value) => match value.integer(ty, facts)? {
                Integer::Signed(value) => Integer::Signed(!value),
                Integer::Unsigned(value) => {
                    let Integer::Unsigned(max) = ty.extreme(Extreme::Maximum)? else {
                        return None;
                    };
                    Integer::Unsigned(max ^ value)
                },
            },
            Self::Calculated { op, lhs, rhs } => {
                calculate(*op, lhs.integer(ty, facts)?, rhs.integer(ty, facts)?)?
            },
            Self::FloatLiteral(_) | Self::Boolean(_) => return None,
        };
        ty.contains(value).then_some(value)
    }

    pub fn float(&self, single_precision: bool) -> Option<f64> {
        let round = |value: f64| {
            if single_precision {
                #[expect(
                    clippy::cast_possible_truncation,
                    reason = "f32 constant evaluation must round at the operand width"
                )]
                let rounded = value as f32;
                f64::from(rounded)
            } else {
                value
            }
        };
        match self {
            Self::FloatLiteral(value) => Some(round(*value)),
            Self::Negated(value) => Some(round(-value.float(single_precision)?)),
            Self::Calculated { op, lhs, rhs } => {
                let left = lhs.float(single_precision)?;
                let right = rhs.float(single_precision)?;
                Some(round(match op {
                    ArithOp::Add => left + right,
                    ArithOp::Sub => left - right,
                    ArithOp::Mul => left * right,
                    ArithOp::Div => left / right,
                    ArithOp::Rem => left % right,
                    ArithOp::Shl | ArithOp::Shr => return None,
                }))
            },
            Self::IntegerLiteral { .. }
            | Self::Boolean(_)
            | Self::BuiltinBoundary { .. }
            | Self::Named(_)
            | Self::Not(_) => None,
        }
    }

    pub fn extreme(&self, ty: IntegerType, facts: &Facts) -> Option<Extreme> {
        self.known_boundary(facts).or_else(|| {
            if matches!(ty, IntegerType::Unsigned(_))
                && let Self::Not(value) = self
                && value.integer(ty, facts).is_some_and(Integer::zero)
            {
                return Some(Extreme::Maximum);
            }
            let value = self.integer(ty, facts)?;
            [Extreme::Minimum, Extreme::Maximum]
                .into_iter()
                .find(|bound| ty.extreme(*bound) == Some(value))
        })
    }
}

fn calculate(op: ArithOp, lhs: Integer, rhs: Integer) -> Option<Integer> {
    macro_rules! checked {
        ($left:expr, $right:expr) => {
            match op {
                ArithOp::Add => $left.checked_add($right),
                ArithOp::Sub => $left.checked_sub($right),
                ArithOp::Mul => $left.checked_mul($right),
                ArithOp::Div => $left.checked_div($right),
                ArithOp::Rem => $left.checked_rem($right),
                ArithOp::BitAnd => Some($left & $right),
                ArithOp::BitOr => Some($left | $right),
                ArithOp::BitXor => Some($left ^ $right),
                ArithOp::Shl | ArithOp::Shr => None,
            }
        };
    }
    match (lhs, rhs) {
        (Integer::Signed(left), Integer::Signed(right)) => {
            checked!(left, right).map(Integer::Signed)
        },
        (Integer::Unsigned(left), Integer::Unsigned(right)) => {
            checked!(left, right).map(Integer::Unsigned)
        },
        (Integer::Signed(_), Integer::Unsigned(_)) | (Integer::Unsigned(_), Integer::Signed(_)) => {
            None
        },
    }
}

pub(crate) fn strip(mut expr: Expr) -> Option<Expr> {
    while let Expr::ParenExpr(paren) = expr {
        expr = paren.expr()?;
    }
    Some(expr)
}

pub(crate) fn tail(block: &ast::BlockExpr) -> Option<Expr> {
    let list = block.stmt_list()?;
    list.r_curly_token()?;
    if list.statements().next().is_some() {
        return None;
    }
    list.tail_expr()
}

pub(crate) fn read_type(facts: &Facts, range: TextRange) -> Option<&Type> {
    facts.type_of(crate::ask(range, Want::Type).span)
}

pub(crate) fn bare_type(mut ty: &Type) -> &Type {
    while let Type::Reference(inner) = ty {
        ty = inner;
    }
    ty
}

pub(crate) fn literal_integer(expr: Expr) -> Option<(u128, bool)> {
    let Expr::Literal(literal) = strip(expr)? else {
        return None;
    };
    let LiteralKind::IntNumber(number) = literal.kind() else {
        return None;
    };
    let (_, _, suffix) = number.split_into_parts();
    Some((number.value().ok()?, suffix.is_empty()))
}
