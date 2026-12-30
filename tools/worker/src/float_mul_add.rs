use ra_ap_syntax::{
    AstNode, SourceFile,
    ast::{self, ArithOp, BinaryOp},
};
use whippy_evidence::{Answer, Reason, Span};

use crate::{
    float_accuracy::{Sema, standard_library},
    vector::unparen,
};

pub fn check(sema: &Sema<'_>, source: &SourceFile, span: Span) -> Result<Answer, Reason> {
    let expression = crate::answer::node::<ast::BinExpr>(source, span).ok_or(Reason::NoNode)?;
    if !standard_library(sema, expression.syntax())? {
        return Ok(Answer::Holds(false));
    }
    let left = expression.lhs().ok_or(Reason::NoNode)?;
    let right = expression.rhs().ok_or(Reason::NoNode)?;
    let assignment = matches!(expression.op_kind(), Some(BinaryOp::Assignment { .. }));
    let eligible = (primitive_float(sema, &left)? && primitive_product(sema, right.clone())?)
        || (!assignment && primitive_float(sema, &right)? && primitive_product(sema, left)?);
    if !eligible {
        return Ok(Answer::Holds(false));
    }
    let parent = expression
        .syntax()
        .ancestors()
        .skip(1)
        .find(|ancestor| !ast::ParenExpr::can_cast(ancestor.kind()))
        .and_then(ast::MethodCallExpr::cast);
    if !assignment
        && let Some(parent) = parent
        && parent.name_ref().is_some_and(|name| name.text() == "sqrt")
        && crate::float_hypot::check(sema, &parent)?
    {
        return Ok(Answer::Holds(false));
    }
    Ok(Answer::Holds(true))
}

fn primitive_float(sema: &Sema<'_>, operand: &ast::Expr) -> Result<bool, Reason> {
    let ty = sema
        .type_of_expr(operand)
        .ok_or(Reason::UnknownType)?
        .original;
    if ty.is_unknown() {
        return Err(Reason::UnknownType);
    }
    Ok(ty.is_float())
}

fn primitive_product(sema: &Sema<'_>, operand: ast::Expr) -> Result<bool, Reason> {
    let Some(ast::Expr::BinExpr(product)) = unparen(operand) else {
        return Ok(false);
    };
    if product.op_kind() != Some(BinaryOp::ArithOp(ArithOp::Mul)) {
        return Ok(false);
    }
    Ok(
        primitive_float(sema, &product.lhs().ok_or(Reason::NoNode)?)?
            && primitive_float(sema, &product.rhs().ok_or(Reason::NoNode)?)?,
    )
}
