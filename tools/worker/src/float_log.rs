use ra_ap_syntax::{
    SourceFile,
    ast::{self, HasArgList},
};
use whippy_evidence::{Answer, Reason, Span};

use crate::{
    float_accuracy::{Precision, Sema, primitive_precision},
    float_power::{ConstantSources, number},
    vector::unparen,
};

pub fn specialized(sema: &Sema<'_>, source: &SourceFile, span: Span) -> Result<Answer, Reason> {
    let call = crate::answer::node::<ast::MethodCallExpr>(source, span).ok_or(Reason::NoNode)?;
    let Some(precision) = primitive_precision(sema, &call)? else {
        return Ok(Answer::Holds(false));
    };
    let argument = call
        .arg_list()
        .and_then(|args| args.args().next())
        .ok_or(Reason::NoNode)?;
    Ok(Answer::Holds(
        number(
            sema,
            argument,
            precision,
            ConstantSources::WrittenAndStandard,
            8,
        )?
        .is_some_and(|value| {
            value.base().is_some() || value.value().to_bits() == 10.0_f64.to_bits()
        }),
    ))
}

pub fn division(sema: &Sema<'_>, source: &SourceFile, span: Span) -> Result<Answer, Reason> {
    let binary = crate::answer::node::<ast::BinExpr>(source, span).ok_or(Reason::NoNode)?;
    let (Some(ast::Expr::MethodCallExpr(left)), Some(ast::Expr::MethodCallExpr(right))) = (
        unparen(binary.lhs().ok_or(Reason::NoNode)?),
        unparen(binary.rhs().ok_or(Reason::NoNode)?),
    ) else {
        return Err(Reason::NoNode);
    };
    let name = left.name_ref().ok_or(Reason::NoNode)?;
    if name.text() != right.name_ref().ok_or(Reason::NoNode)?.text() {
        return Ok(Answer::Holds(false));
    }
    let Some(precision) = primitive_precision(sema, &left)? else {
        return Ok(Answer::Holds(false));
    };
    if primitive_precision(sema, &right)? != Some(precision) {
        return Ok(Answer::Holds(false));
    }
    let matches = match name.text() {
        "ln" | "log2" | "log10" => true,
        "log" => {
            let left = left
                .arg_list()
                .and_then(|args| args.args().next())
                .ok_or(Reason::NoNode)?;
            let right = right
                .arg_list()
                .and_then(|args| args.args().next())
                .ok_or(Reason::NoNode)?;
            same_base(sema, left, right, precision)?
        },
        _ => false,
    };
    Ok(Answer::Holds(matches))
}

fn same_base(
    sema: &Sema<'_>,
    left: ast::Expr,
    right: ast::Expr,
    precision: Precision,
) -> Result<bool, Reason> {
    let left = unparen(left).ok_or(Reason::NoNode)?;
    let right = unparen(right).ok_or(Reason::NoNode)?;
    if let (ast::Expr::PathExpr(first), ast::Expr::PathExpr(second)) = (&left, &right)
        && crate::equal_operands::same_place(sema, first, second)?
    {
        return Ok(true);
    }
    let (Some(left), Some(right)) = (
        number(sema, left, precision, ConstantSources::Resolved, 8)?,
        number(sema, right, precision, ConstantSources::Resolved, 8)?,
    ) else {
        return Ok(false);
    };
    let left = left.value();
    let right = right.value();
    Ok(!left.is_nan()
        && !right.is_nan()
        && (left.to_bits() == right.to_bits()
            || (left.abs().to_bits() == 0 && right.abs().to_bits() == 0)))
}
