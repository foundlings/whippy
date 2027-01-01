use ra_ap_hir::{ModuleDef, PathResolution};
use ra_ap_syntax::{
    SourceFile,
    ast::{self, ArithOp, BinaryOp, HasArgList, UnaryOp},
};
use whippy_evidence::{Answer, PowerBase, PowerExponent, PowerFindings, Reason, Span};

use crate::float_accuracy::{Number, Precision, Sema, literal_number, primitive_precision};

impl Number {
    pub(crate) fn value(&self) -> f64 {
        match *self {
            Self::Single(value) => f64::from(value),
            Self::Double(value) => value,
        }
    }

    pub(crate) fn base(&self) -> Option<PowerBase> {
        if self.value().to_bits() == 2.0_f64.to_bits() {
            return Some(PowerBase::Two);
        }
        let euler = match *self {
            Self::Single(value) => value.to_bits() == std::f32::consts::E.to_bits(),
            Self::Double(value) => value.to_bits() == std::f64::consts::E.to_bits(),
        };
        euler.then_some(PowerBase::Euler)
    }

    fn exponent(&self) -> Option<PowerExponent> {
        let value = self.value();
        if value.to_bits() == 0.5_f64.to_bits() {
            return Some(PowerExponent::SquareRoot);
        }
        let third = match *self {
            Self::Single(value) => value.to_bits() == (1.0_f32 / 3.0).to_bits(),
            Self::Double(value) => value.to_bits() == (1.0_f64 / 3.0).to_bits(),
        };
        if third {
            return Some(PowerExponent::CubeRoot);
        }
        let bounds = match self {
            Self::Single(_) => -16_777_215.0_f64..16_777_216.0_f64,
            Self::Double(_) => -2_147_483_648.0_f64..2_147_483_648.0_f64,
        };
        (bounds.contains(&value) && value.fract().abs().to_bits() == 0.0_f64.to_bits())
            .then_some(PowerExponent::Integer)
    }
}

pub fn check(sema: &Sema<'_>, source: &SourceFile, span: Span) -> Result<Answer, Reason> {
    let call = crate::answer::node::<ast::MethodCallExpr>(source, span).ok_or(Reason::NoNode)?;
    let Some(precision) = primitive_precision(sema, &call)? else {
        return Ok(Answer::FloatPower(PowerFindings {
            base: None,
            exponent: None,
        }));
    };
    let receiver = call.receiver().ok_or(Reason::NoNode)?;
    let arguments = call.arg_list().ok_or(Reason::NoNode)?;
    let argument = arguments.args().next().ok_or(Reason::NoNode)?;
    let base = number(sema, receiver, precision, ConstantSources::Resolved, 8)?
        .and_then(|value| value.base());
    let exponent = number(sema, argument, precision, ConstantSources::Resolved, 8)?
        .and_then(|value| value.exponent());
    Ok(Answer::FloatPower(PowerFindings { base, exponent }))
}

#[derive(Clone, Copy)]
pub(crate) enum ConstantSources {
    WrittenAndStandard,
    Resolved,
}

pub(crate) fn number(
    sema: &Sema<'_>,
    expression: ast::Expr,
    precision: Precision,
    sources: ConstantSources,
    depth: u8,
) -> Result<Option<Number>, Reason> {
    let Some(next) = depth.checked_sub(1) else {
        return Err(Reason::Unresolved);
    };
    let expression = crate::vector::unparen(expression).ok_or(Reason::NoNode)?;
    #[expect(
        clippy::wildcard_enum_match_arm,
        reason = "Only literal arithmetic and resolved constants provide a power value"
    )]
    match expression {
        ast::Expr::Literal(literal) => literal_number(&literal, precision),
        ast::Expr::PathExpr(path) => {
            let Some(PathResolution::Def(ModuleDef::Const(constant))) =
                path.path().and_then(|path| sema.resolve_path(&path))
            else {
                return Ok(None);
            };
            let definition = ModuleDef::Const(constant);
            if let Some(path) = crate::definition::builtin_path(sema.db, definition) {
                let standard = match precision {
                    Precision::Single if path.ends_with("f32::consts::PI") => {
                        Some(Number::Single(std::f32::consts::PI))
                    },
                    Precision::Double if path.ends_with("f64::consts::PI") => {
                        Some(Number::Double(std::f64::consts::PI))
                    },
                    Precision::Single if path.ends_with("f32::consts::E") => {
                        Some(Number::Single(std::f32::consts::E))
                    },
                    Precision::Double if path.ends_with("f64::consts::E") => {
                        Some(Number::Double(std::f64::consts::E))
                    },
                    Precision::Single | Precision::Double => None,
                };
                if standard.is_some() {
                    return Ok(standard);
                }
            }
            if matches!(sources, ConstantSources::WrittenAndStandard) {
                return Ok(None);
            }
            let Some(body) = sema.source(constant).and_then(|source| source.value.body()) else {
                return Ok(None);
            };
            number(sema, body, precision, sources, next)
        },
        ast::Expr::PrefixExpr(prefix) if prefix.op_kind() == Some(UnaryOp::Neg) => {
            let operand = prefix.expr().ok_or(Reason::NoNode)?;
            Ok(
                number(sema, operand, precision, sources, next)?.map(|value| match value {
                    Number::Single(value) => Number::Single(-value),
                    Number::Double(value) => Number::Double(-value),
                }),
            )
        },
        ast::Expr::BinExpr(binary) if binary.op_kind() == Some(BinaryOp::ArithOp(ArithOp::Div)) => {
            let left = number(
                sema,
                binary.lhs().ok_or(Reason::NoNode)?,
                precision,
                sources,
                next,
            )?;
            let right = number(
                sema,
                binary.rhs().ok_or(Reason::NoNode)?,
                precision,
                sources,
                next,
            )?;
            Ok(match (left, right) {
                (Some(Number::Single(left)), Some(Number::Single(right))) => {
                    Some(Number::Single(left / right))
                },
                (Some(Number::Double(left)), Some(Number::Double(right))) => {
                    Some(Number::Double(left / right))
                },
                _ => None,
            })
        },
        _ => Ok(None),
    }
}
