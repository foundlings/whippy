//! Closed standard Duration constructor values used by unchecked subtraction.
use std::time::Duration;

use ra_ap_hir::Semantics;
use ra_ap_ide_db::RootDatabase;
use ra_ap_syntax::{
    AstNode, SourceFile, ast,
    ast::{LiteralKind, HasArgList},
};
use whippy_evidence::{Answer, Constant, Definition, Origin, Owner, Reason, Span};

use crate::float_accuracy::Precision;

const NANOS_PER_SECOND: u128 = 1_000_000_000;
const MAX_NANOSECONDS: u128 = 18_446_744_073_709_551_615_999_999_999;
const MAX_SECONDS_F32: f32 = f32::from_bits(0x5f80_0000);
const MAX_SECONDS_F64: f64 = f64::from_bits(0x43f0_0000_0000_0000);

type Sema<'db> = Semantics<'db, RootDatabase>;

pub fn nanoseconds(sema: &Sema<'_>, source: &SourceFile, span: Span) -> Result<Answer, Reason> {
    let expression = crate::answer::node::<ast::Expr>(source, span).ok_or(Reason::NoNode)?;
    let Some(value) = duration_nanoseconds(sema, &expression)? else {
        return Ok(Answer::Constant(Constant::Unknown));
    };
    let Ok(value) = i128::try_from(value) else {
        return Ok(Answer::Constant(Constant::Unknown));
    };
    Ok(Answer::Constant(Constant::Integer(value)))
}

pub fn standard_sub_method(
    sema: &Sema<'_>,
    source: &SourceFile,
    span: Span,
) -> Result<Answer, Reason> {
    let call = crate::answer::node::<ast::MethodCallExpr>(source, span).ok_or(Reason::NoNode)?;
    let function = sema.resolve_method_call(&call).ok_or(Reason::Unresolved)?;
    Ok(Answer::Holds(
        function.name(sema.db).as_str() == "sub"
            && (crate::definition::builtin_trait_method(sema.db, function, "ops::arith::Sub")
                || crate::definition::builtin_trait_method(sema.db, function, "ops::Sub")),
    ))
}

fn duration_nanoseconds(sema: &Sema<'_>, expression: &ast::Expr) -> Result<Option<u128>, Reason> {
    if let ast::Expr::CallExpr(call) = expression {
        let Some(Definition::Method {
            owner:
                Owner::Inherent {
                    origin: Origin::Builtin,
                    path,
                },
            name,
        }) = crate::definition::call(sema, call)
        else {
            return Ok(None);
        };
        if path != "time::Duration" {
            return Ok(None);
        }
        let arguments = call
            .arg_list()
            .ok_or(Reason::NoNode)?
            .args()
            .collect::<Vec<_>>();
        return constructor_nanoseconds(sema, &name, &arguments);
    }
    // Named constants and other paths remain unknown. This keeps the evidence
    // limited to directly written constructor expressions and avoids broad CTFE.
    Ok(None)
}

fn constructor_nanoseconds(
    sema: &Sema<'_>,
    name: &str,
    arguments: &[ast::Expr],
) -> Result<Option<u128>, Reason> {
    let integer = |index: usize| -> Result<Option<u128>, Reason> {
        let Some(argument) = arguments.get(index) else {
            return Ok(None);
        };
        if arguments_have_indirect_syntax(argument) {
            return Ok(None);
        }
        let value = crate::constant::direct(sema, argument)?;
        Ok(match value {
            Constant::Integer(value) => u128::try_from(value).ok(),
            Constant::Runtime | Constant::Unknown => None,
        })
    };
    let scaled = |index: usize, factor: u128| -> Result<Option<u128>, Reason> {
        Ok(integer(index)?.and_then(|value| value.checked_mul(factor)))
    };
    let value = match name {
        "new" if arguments.len() == 2 => {
            let Some(seconds) = integer(0)? else {
                return Ok(None);
            };
            let Some(nanoseconds) = integer(1)? else {
                return Ok(None);
            };
            seconds
                .checked_mul(NANOS_PER_SECOND)
                .and_then(|total| total.checked_add(nanoseconds))
        },
        "from_nanos" | "from_nanos_u128" if arguments.len() == 1 => integer(0)?,
        "from_micros" if arguments.len() == 1 => scaled(0, 1_000)?,
        "from_millis" if arguments.len() == 1 => scaled(0, 1_000_000)?,
        "from_secs" if arguments.len() == 1 => scaled(0, NANOS_PER_SECOND)?,
        "from_mins" if arguments.len() == 1 => scaled(0, 60 * NANOS_PER_SECOND)?,
        "from_hours" if arguments.len() == 1 => scaled(0, 60 * 60 * NANOS_PER_SECOND)?,
        "from_days" if arguments.len() == 1 => scaled(0, 24 * 60 * 60 * NANOS_PER_SECOND)?,
        "from_weeks" if arguments.len() == 1 => scaled(0, 7 * 24 * 60 * 60 * NANOS_PER_SECOND)?,
        "from_secs_f32" if arguments.len() == 1 => {
            return floating_seconds(arguments.first().ok_or(Reason::NoNode)?, Precision::Single);
        },
        "from_secs_f64" if arguments.len() == 1 => {
            return floating_seconds(arguments.first().ok_or(Reason::NoNode)?, Precision::Double);
        },
        _ => return Ok(None),
    };
    Ok(value.filter(|value| *value <= MAX_NANOSECONDS))
}

fn floating_seconds(expression: &ast::Expr, precision: Precision) -> Result<Option<u128>, Reason> {
    if arguments_have_indirect_syntax(expression) {
        return Ok(None);
    }
    let ast::Expr::Literal(literal) = expression else {
        return Ok(None);
    };
    if !matches!(literal.kind(), LiteralKind::FloatNumber(_)) {
        return Ok(None);
    }
    match crate::float_accuracy::literal_number(literal, precision)? {
        Some(crate::float_accuracy::Number::Single(seconds))
            if precision == Precision::Single
                && seconds.is_finite()
                && seconds >= 0.0
                && seconds < MAX_SECONDS_F32 =>
        {
            Ok(Some(Duration::from_secs_f32(seconds).as_nanos()))
        },
        Some(crate::float_accuracy::Number::Double(seconds))
            if precision == Precision::Double
                && seconds.is_finite()
                && seconds >= 0.0
                && seconds < MAX_SECONDS_F64 =>
        {
            Ok(Some(Duration::from_secs_f64(seconds).as_nanos()))
        },
        Some(
            crate::float_accuracy::Number::Single(_) | crate::float_accuracy::Number::Double(_),
        )
        | None => Ok(None),
    }
}

fn arguments_have_indirect_syntax(expression: &ast::Expr) -> bool {
    expression
        .syntax()
        .descendants()
        .any(|node| ast::PathExpr::can_cast(node.kind()) || ast::MacroExpr::can_cast(node.kind()))
}
