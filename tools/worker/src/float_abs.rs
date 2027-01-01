use ra_ap_syntax::{AstNode, SourceFile, ast};
use whippy_evidence::{Answer, Reason, Span};

use crate::{answer::node, float_accuracy::Sema, vector::unparen};

pub fn check(sema: &Sema<'_>, source: &SourceFile, span: Span) -> Result<Answer, Reason> {
    let branch = node::<ast::IfExpr>(source, span).ok_or(Reason::NoNode)?;
    let condition = branch.condition().and_then(|condition| condition.expr()).ok_or(Reason::NoNode)?;
    let tested = match unparen(condition).ok_or(Reason::NoNode)? {
        ast::Expr::BinExpr(comparison) => {
            let left = comparison.lhs().ok_or(Reason::NoNode)?;
            let right = comparison.rhs().ok_or(Reason::NoNode)?;
            let (tested, zero) = match comparison.op_kind() {
                Some(ast::BinaryOp::CmpOp(ast::CmpOp::Ord { ordering, .. })) => match ordering {
                    ast::Ordering::Greater if !is_zero(&left) && is_zero(&right) => (left, right),
                    ast::Ordering::Less if !is_zero(&left) && is_zero(&right) => (left, right),
                    ast::Ordering::Less if is_zero(&left) && !is_zero(&right) => (right, left),
                    ast::Ordering::Greater if is_zero(&left) && !is_zero(&right) => (right, left),
                    _ => return Ok(Answer::Holds(false)),
                },
                _ => return Ok(Answer::Holds(false)),
            };
            if !is_zero(&zero) { return Ok(Answer::Holds(false)); }
            tested
        },
        _ => return Ok(Answer::Holds(false)),
    };
    let ty = sema.type_of_expr(&tested).ok_or(Reason::UnknownType)?.original;
    if ty.is_unknown() { return Err(Reason::UnknownType); }
    if !ty.is_float() { return Ok(Answer::Holds(false)); }
    let then = branch.then_branch().ok_or(Reason::NoNode)?;
    let Some(ast::ElseBranch::Block(otherwise)) = branch.else_branch() else {
        return Ok(Answer::Holds(false));
    };
    let then = tail(then).ok_or(Reason::NoNode)?;
    let otherwise = tail(otherwise).ok_or(Reason::NoNode)?;
    let then_positive = same(&then, &tested);
    let else_positive = same(&otherwise, &tested);
    let then_negative = negative_of(&then, &tested);
    let else_negative = negative_of(&otherwise, &tested);
    Ok(Answer::Holds((then_positive && else_negative) || (then_negative && else_positive)))
}

fn tail(block: ast::BlockExpr) -> Option<ast::Expr> {
    unparen(block.tail_expr()?)
}

fn same(left: &ast::Expr, right: &ast::Expr) -> bool {
    left.syntax().text() == right.syntax().text()
}

fn negative_of(expression: &ast::Expr, positive: &ast::Expr) -> bool {
    let Some(ast::Expr::PrefixExpr(prefix)) = unparen(expression.clone()) else { return false; };
    prefix.op_kind() == Some(ast::UnaryOp::Neg)
        && prefix.expr().and_then(unparen).is_some_and(|value| same(&value, positive))
}

fn is_zero(expression: &ast::Expr) -> bool {
    let text = expression.syntax().text().to_string();
    let text = text.trim().trim_matches('(').trim_matches(')');
    let numeric = text.strip_suffix("f32").or_else(|| text.strip_suffix("f64")).unwrap_or(text);
    let numeric = numeric.strip_prefix('-').or_else(|| numeric.strip_prefix('+')).unwrap_or(numeric);
    let mantissa = numeric.split(['e', 'E']).next().unwrap_or(numeric).replace('_', "");
    !mantissa.is_empty() && mantissa.contains('0') && mantissa.chars().all(|character| character == '0' || character == '.')
}
