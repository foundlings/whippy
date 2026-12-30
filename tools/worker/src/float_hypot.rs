use ra_ap_syntax::ast::{self, ArithOp, BinaryOp, HasArgList};
use whippy_evidence::{Constant, Reason};

use crate::{
    float_accuracy::{Sema, primitive_precision},
    vector::unparen,
};

pub fn check(sema: &Sema<'_>, sqrt: &ast::MethodCallExpr) -> Result<bool, Reason> {
    let receiver = unparen(sqrt.receiver().ok_or(Reason::NoNode)?).ok_or(Reason::NoNode)?;
    if let ast::Expr::BinExpr(addition) = receiver {
        if addition.op_kind() != Some(BinaryOp::ArithOp(ArithOp::Add)) {
            return Ok(false);
        }
        let left = unparen(addition.lhs().ok_or(Reason::NoNode)?).ok_or(Reason::NoNode)?;
        let right = unparen(addition.rhs().ok_or(Reason::NoNode)?).ok_or(Reason::NoNode)?;
        return match (left, right) {
            (ast::Expr::BinExpr(left), ast::Expr::BinExpr(right)) => {
                Ok(square_product(sema, &left)? && square_product(sema, &right)?)
            },
            (ast::Expr::MethodCallExpr(left), ast::Expr::MethodCallExpr(right)) => {
                Ok(square_power(sema, &left)? && square_power(sema, &right)?)
            },
            _ => Ok(false),
        };
    }
    let ast::Expr::MethodCallExpr(call) = receiver else {
        return Ok(false);
    };
    if !call.name_ref().is_some_and(|name| name.text() == "mul_add")
        || primitive_precision(sema, &call)?.is_none()
    {
        return Ok(false);
    }
    let repeated = call.receiver().ok_or(Reason::NoNode)?;
    let args = call.arg_list().ok_or(Reason::NoNode)?;
    let mut args = args.args();
    let first = args.next().ok_or(Reason::NoNode)?;
    let second = unparen(args.next().ok_or(Reason::NoNode)?).ok_or(Reason::NoNode)?;
    let ast::Expr::BinExpr(second) = second else {
        return Ok(false);
    };
    Ok(args.next().is_none()
        && same_float(sema, repeated, first, 8)?
        && square_product(sema, &second)?)
}

pub(crate) fn enclosing_hypotenuse(
    sema: &Sema<'_>,
    expression: &ra_ap_syntax::SyntaxNode,
) -> Result<bool, Reason> {
    use ra_ap_syntax::AstNode;

    let parent = expression
        .ancestors()
        .skip(1)
        .find(|ancestor| !ast::ParenExpr::can_cast(ancestor.kind()))
        .and_then(ast::MethodCallExpr::cast);
    let Some(parent) =
        parent.filter(|call| call.name_ref().is_some_and(|name| name.text() == "sqrt"))
    else {
        return Ok(false);
    };
    check(sema, &parent)
}

pub(crate) fn square_power(sema: &Sema<'_>, call: &ast::MethodCallExpr) -> Result<bool, Reason> {
    if !call.name_ref().is_some_and(|name| name.text() == "powi")
        || primitive_precision(sema, call)?.is_none()
    {
        return Ok(false);
    }
    let arguments = call.arg_list().ok_or(Reason::NoNode)?;
    let mut arguments = arguments.args();
    let exponent = arguments.next().ok_or(Reason::NoNode)?;
    Ok(arguments.next().is_none()
        && crate::constant::direct(sema, &exponent)? == Constant::Integer(2))
}

fn square_product(sema: &Sema<'_>, product: &ast::BinExpr) -> Result<bool, Reason> {
    if product.op_kind() != Some(BinaryOp::ArithOp(ArithOp::Mul)) {
        return Ok(false);
    }
    same_float(
        sema,
        product.lhs().ok_or(Reason::NoNode)?,
        product.rhs().ok_or(Reason::NoNode)?,
        8,
    )
}

fn same_float(
    sema: &Sema<'_>,
    first: ast::Expr,
    second: ast::Expr,
    depth: u8,
) -> Result<bool, Reason> {
    let Some(next) = depth.checked_sub(1) else {
        return Err(Reason::Unresolved);
    };
    let first = unparen(first).ok_or(Reason::NoNode)?;
    let second = unparen(second).ok_or(Reason::NoNode)?;
    for operand in [&first, &second] {
        let ty = sema
            .type_of_expr(operand)
            .ok_or(Reason::UnknownType)?
            .original;
        if ty.is_unknown() {
            return Err(Reason::UnknownType);
        }
        if !ty.is_float() {
            return Ok(false);
        }
    }
    match (first, second) {
        (ast::Expr::PathExpr(first), ast::Expr::PathExpr(second)) => {
            crate::equal_operands::same_place(sema, &first, &second)
        },
        (ast::Expr::Literal(first), ast::Expr::Literal(second)) => {
            use ra_ap_syntax::AstNode;
            Ok(first.syntax().text() == second.syntax().text())
        },
        (ast::Expr::BinExpr(first), ast::Expr::BinExpr(second))
            if first.op_kind() == second.op_kind() =>
        {
            match first.op_kind() {
                Some(BinaryOp::ArithOp(
                    ArithOp::Add | ArithOp::Sub | ArithOp::Mul | ArithOp::Div,
                )) => Ok(same_float(
                    sema,
                    first.lhs().ok_or(Reason::NoNode)?,
                    second.lhs().ok_or(Reason::NoNode)?,
                    next,
                )? && same_float(
                    sema,
                    first.rhs().ok_or(Reason::NoNode)?,
                    second.rhs().ok_or(Reason::NoNode)?,
                    next,
                )?),
                _ => Ok(false),
            }
        },
        _ => Ok(false),
    }
}
