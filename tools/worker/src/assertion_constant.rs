//! Small boolean constant evaluator for written assertions.
use ra_ap_hir::{ModuleDef, PathResolution, Semantics};
use ra_ap_ide_db::RootDatabase;
use ra_ap_syntax::{
    ast::{self, ArithOp, BinaryOp, CmpOp, LiteralKind, LogicOp, UnaryOp},
};

type Sema<'db> = Semantics<'db, RootDatabase>;

pub(crate) struct Evaluation<T> {
    value: T,
    pub(crate) named: bool,
}

impl<T> Evaluation<T> {
    pub(crate) fn value(&self) -> &T {
        &self.value
    }
}

pub(crate) fn boolean(sema: &Sema<'_>, expr: &ast::Expr) -> Option<Evaluation<bool>> {
    boolean_inner(sema, expr, 12)
}

#[expect(
    clippy::wildcard_enum_match_arm,
    reason = "unlisted AST forms have no proven constant value"
)]
fn boolean_inner(sema: &Sema<'_>, expr: &ast::Expr, remaining: u8) -> Option<Evaluation<bool>> {
    let next = remaining.checked_sub(1)?;
    match expr {
        ast::Expr::Literal(literal) => {
            let LiteralKind::Bool(value) = literal.kind() else {
                return None;
            };
            Some(Evaluation {
                value,
                named: false,
            })
        },
        ast::Expr::ParenExpr(paren) => boolean_inner(sema, &paren.expr()?, next),
        ast::Expr::PrefixExpr(prefix) if prefix.op_kind() == Some(UnaryOp::Not) => {
            let inner = boolean_inner(sema, &prefix.expr()?, next)?;
            Some(Evaluation {
                value: !inner.value,
                named: inner.named,
            })
        },
        ast::Expr::PathExpr(path) => {
            let PathResolution::Def(ModuleDef::Const(constant)) =
                sema.resolve_path(&path.path()?)?
            else {
                return None;
            };
            let source = sema.source(constant)?;
            sema.parse_or_expand(source.file_id);
            let result = boolean_inner(sema, &source.value.body()?, next)?;
            Some(Evaluation {
                value: result.value,
                named: true,
            })
        },
        ast::Expr::BinExpr(expr) => {
            let lhs = expr.lhs()?;
            let rhs = expr.rhs()?;
            match expr.op_kind()? {
                BinaryOp::LogicOp(op) => {
                    // Require both sides to be constant even when one short circuits.
                    let left = boolean_inner(sema, &lhs, next)?;
                    let right = boolean_inner(sema, &rhs, next)?;
                    let value = match op {
                        LogicOp::And => left.value && right.value,
                        LogicOp::Or => left.value || right.value,
                    };
                    Some(Evaluation {
                        value,
                        named: left.named || right.named,
                    })
                },
                BinaryOp::CmpOp(op) => {
                    if let Some(left) = boolean_inner(sema, &lhs, next)
                        && let Some(right) = boolean_inner(sema, &rhs, next)
                    {
                        return Some(Evaluation {
                            value: compare(op, &left.value, &right.value),
                            named: left.named || right.named,
                        });
                    }
                    let left = integer(sema, &lhs, next)?;
                    let right = integer(sema, &rhs, next)?;
                    Some(Evaluation {
                        value: compare(op, &left, &right),
                        named: false,
                    })
                },
                BinaryOp::ArithOp(_) | BinaryOp::Assignment { .. } => None,
            }
        },
        _ => None,
    }
}

fn compare<T: Ord>(op: CmpOp, left: &T, right: &T) -> bool {
    match op {
        CmpOp::Eq { negated } => (left == right) ^ negated,
        CmpOp::Ord {
            ordering: ast::Ordering::Less,
            strict,
        } => left < right || (!strict && left == right),
        CmpOp::Ord {
            ordering: ast::Ordering::Greater,
            strict,
        } => left > right || (!strict && left == right),
    }
}

#[expect(
    clippy::wildcard_enum_match_arm,
    reason = "unlisted AST forms have no proven integer value"
)]
fn integer(sema: &Sema<'_>, expr: &ast::Expr, remaining: u8) -> Option<i64> {
    let next = remaining.checked_sub(1)?;
    let ty = sema.type_of_expr(expr)?.original;
    if !ty.is_int_or_uint() {
        return None;
    }
    let value = match expr {
        ast::Expr::Literal(literal) => {
            let LiteralKind::IntNumber(number) = literal.kind() else {
                return None;
            };
            let radix = match number.radix() {
                ast::Radix::Binary => 2,
                ast::Radix::Octal => 8,
                ast::Radix::Decimal => 10,
                ast::Radix::Hexadecimal => 16,
            };
            let (_, digits, _) = number.split_into_parts();
            let mut digits = digits.chars().filter(|digit| *digit != '_');
            let first = i64::from(digits.next()?.to_digit(radix)?);
            digits.try_fold(first, |value, digit| {
                let value = value
                    .checked_mul(i64::from(radix))?
                    .checked_add(i64::from(digit.to_digit(radix)?))?;
                (value <= 127).then_some(value)
            })?
        },
        ast::Expr::ParenExpr(paren) => integer(sema, &paren.expr()?, next)?,
        ast::Expr::PrefixExpr(prefix) if prefix.op_kind() == Some(UnaryOp::Neg) => {
            integer(sema, &prefix.expr()?, next)?.checked_neg()?
        },
        ast::Expr::BinExpr(binary) => {
            let left = integer(sema, &binary.lhs()?, next)?;
            let right = integer(sema, &binary.rhs()?, next)?;
            match binary.op_kind()? {
                BinaryOp::ArithOp(ArithOp::Add) => left.checked_add(right)?,
                BinaryOp::ArithOp(ArithOp::Sub) => left.checked_sub(right)?,
                BinaryOp::ArithOp(ArithOp::Mul) => left.checked_mul(right)?,
                BinaryOp::ArithOp(
                    ArithOp::Div
                    | ArithOp::Rem
                    | ArithOp::Shl
                    | ArithOp::Shr
                    | ArithOp::BitXor
                    | ArithOp::BitOr
                    | ArithOp::BitAnd,
                )
                | BinaryOp::LogicOp(_)
                | BinaryOp::CmpOp(_)
                | BinaryOp::Assignment { .. } => return None,
            }
        },
        _ => return None,
    };
    // This closed range fits every signed integer and its nonnegative half
    // fits every unsigned integer. Every intermediate is checked here.
    let minimum = if ty.as_builtin()?.is_uint() { 0 } else { -127 };
    (minimum..=127).contains(&value).then_some(value)
}
