use ra_ap_hir::{ModuleDef, PathResolution, Type};
use ra_ap_syntax::{SourceFile, ast};
use whippy_evidence::{Answer, FloatComparison, FloatConstValue, Reason, Span};

use crate::{answer::node, extraction::Sema};

pub fn of(sema: &Sema<'_>, source: &SourceFile, span: Span) -> Result<Answer, Reason> {
    if let Some(call) = node::<ast::MacroCall>(source, span) {
        return crate::float_assertions::of(sema, &call);
    }
    let comparison = node::<ast::BinExpr>(source, span).ok_or(Reason::NoNode)?;
    let left = comparison.lhs().ok_or(Reason::NoNode)?;
    let right = comparison.rhs().ok_or(Reason::NoNode)?;
    if is_signum(sema, &left)? && is_signum(sema, &right)? {
        return Ok(Answer::FloatComparison(FloatComparison::Excluded));
    }

    let mut ty: Type<'_> = sema
        .type_of_expr(&left)
        .ok_or(Reason::UnknownType)?
        .original;
    if ty.contains_unknown() {
        return Err(Reason::UnknownType);
    }
    while let Some((referent, _)) = ty.as_reference() {
        ty = referent;
    }
    let comparison = if ty.is_float() {
        FloatComparison::Scalar
    } else if ty
        .as_array(sema.db)
        .is_some_and(|(element, _)| element.is_float())
    {
        FloatComparison::Array
    } else {
        FloatComparison::Excluded
    };
    if comparison != FloatComparison::Excluded && (excluded(sema, left)? || excluded(sema, right)?)
    {
        return Ok(Answer::FloatComparison(FloatComparison::Excluded));
    }
    Ok(Answer::FloatComparison(comparison))
}

fn is_signum(sema: &Sema<'_>, expression: &ast::Expr) -> Result<bool, Reason> {
    let mut expression = expression.clone();
    while let ast::Expr::ParenExpr(paren) = expression {
        expression = paren.expr().ok_or(Reason::NoNode)?;
    }
    if let ast::Expr::PrefixExpr(prefix) = expression {
        if prefix.op_kind() == Some(ast::UnaryOp::Neg) {
            return is_signum(sema, &prefix.expr().ok_or(Reason::NoNode)?);
        }
        return Ok(false);
    }
    let ast::Expr::MethodCallExpr(call) = expression else {
        return Ok(false);
    };
    let Some(name) = call.name_ref() else {
        return Err(Reason::NoNode);
    };
    if name.text() != "signum" {
        return Ok(false);
    }
    let receiver = call.receiver().ok_or(Reason::NoNode)?;
    let ty = sema
        .type_of_expr(&receiver)
        .ok_or(Reason::UnknownType)?
        .original;
    if ty.contains_unknown() {
        return Err(Reason::UnknownType);
    }
    Ok(ty.is_float())
}

fn excluded(sema: &Sema<'_>, expression: ast::Expr) -> Result<bool, Reason> {
    match expression {
        ast::Expr::RefExpr(reference) => excluded(sema, reference.expr().ok_or(Reason::NoNode)?),
        ast::Expr::ParenExpr(paren) => excluded(sema, paren.expr().ok_or(Reason::NoNode)?),
        ast::Expr::PathExpr(path) => Ok(matches!(
            sema.resolve_path(&path.path().ok_or(Reason::NoNode)?)
                .ok_or(Reason::Unresolved)?,
            PathResolution::Def(ModuleDef::Const(_))
        )),
        ast::Expr::ArrayExpr(array) => allowed_array(sema, array),
        ast::Expr::IndexExpr(index) => {
            let Some(ast::Expr::PathExpr(base)) = index.base() else {
                return Ok(false);
            };
            let Some(PathResolution::Def(ModuleDef::Const(item))) =
                sema.resolve_path(&base.path().ok_or(Reason::NoNode)?)
            else {
                return Ok(false);
            };
            let declaration = sema.source(item).ok_or(Reason::Unresolved)?;
            let Some(ast::Expr::ArrayExpr(array)) = declaration.value.body() else {
                return Ok(false);
            };
            allowed_array(sema, array)
        },
        ast::Expr::BinExpr(binary) => Ok(named_operand(sema, binary.lhs().ok_or(Reason::NoNode)?)?
            || named_operand(sema, binary.rhs().ok_or(Reason::NoNode)?)?),
        other => allowed_literal(sema, other),
    }
}

fn named_operand(sema: &Sema<'_>, expression: ast::Expr) -> Result<bool, Reason> {
    match expression {
        ast::Expr::PathExpr(_) | ast::Expr::BinExpr(_) => excluded(sema, expression),
        _ => Ok(false),
    }
}

fn allowed_array(sema: &Sema<'_>, array: ast::ArrayExpr) -> Result<bool, Reason> {
    let ast::ArrayExprKind::ElementList(items) = array.kind() else {
        return Ok(false);
    };
    for item in items {
        if !allowed_literal(sema, item)? {
            return Ok(false);
        }
    }
    Ok(true)
}

fn allowed_literal(sema: &Sema<'_>, expr: ast::Expr) -> Result<bool, Reason> {
    Ok(matches!(
        crate::float_cmp_const::value_of_expression(sema, expr)?,
        Answer::FloatConstValue(FloatConstValue::Zero | FloatConstValue::Infinite)
    ))
}
