use ra_ap_syntax::{SourceFile, ast::{self, ArithOp, BinaryOp}};
use whippy_evidence::{Answer, FloatAngle, Reason, Span};

use crate::{
    float_accuracy::{Number, Precision, Sema, primitive_precision},
    float_power::{self, ConstantSources},
};

pub fn check(sema: &Sema<'_>, source: &SourceFile, span: Span) -> Result<Answer, Reason> {
    let expression = crate::answer::node::<ast::BinExpr>(source, span).ok_or(Reason::NoNode)?;
    if expression.op_kind() != Some(BinaryOp::ArithOp(ArithOp::Div)) {
        return Ok(Answer::Holds(false));
    }
    let numerator = expression.lhs().ok_or(Reason::NoNode)?;
    let denominator = expression.rhs().ok_or(Reason::NoNode)?;
    let Some(precision) = primitive_precision(sema, &numerator)? else {
        return Ok(Answer::Holds(false));
    };
    let ast::Expr::BinExpr(product) = crate::vector::unparen(numerator).ok_or(Reason::NoNode)? else {
        return Ok(Answer::Holds(false));
    };
    if product.op_kind() != Some(BinaryOp::ArithOp(ArithOp::Mul)) {
        return Ok(Answer::Holds(false));
    }
    let multiplier = product.rhs().ok_or(Reason::NoNode)?;
    if primitive_precision(sema, &multiplier)? != Some(precision)
        || primitive_precision(sema, &denominator)? != Some(precision)
    {
        return Ok(Answer::Holds(false));
    }
    let multiplier = float_power::number(sema, multiplier, precision, ConstantSources::Resolved, 8)?;
    let divisor = float_power::number(sema, denominator, precision, ConstantSources::Resolved, 8)?;
    let angle = match (precision, multiplier, divisor) {
        (Precision::Single, Some(Number::Single(multiplier)), Some(Number::Single(divisor))) => {
            if multiplier == 180.0_f32 && divisor.to_bits() == std::f32::consts::PI.to_bits() {
                Some(FloatAngle::Degrees)
            } else if multiplier.to_bits() == std::f32::consts::PI.to_bits() && divisor == 180.0_f32 {
                Some(FloatAngle::Radians)
            } else { None }
        }
        (Precision::Double, Some(Number::Double(multiplier)), Some(Number::Double(divisor))) => {
            if multiplier == 180.0_f64 && divisor.to_bits() == std::f64::consts::PI.to_bits() {
                Some(FloatAngle::Degrees)
            } else if multiplier.to_bits() == std::f64::consts::PI.to_bits() && divisor == 180.0_f64 {
                Some(FloatAngle::Radians)
            } else { None }
        }
        _ => None,
    };
    Ok(angle.map_or(Answer::Holds(false), Answer::FloatAngle))
}
