use ra_ap_hir::{ModuleDef, PathResolution, Type};
use ra_ap_syntax::{SourceFile, ast};
use whippy_evidence::{Answer, FloatComparison, Reason, Span};

use crate::{answer::node, extraction::Sema};

pub fn of(sema: &Sema<'_>, source: &SourceFile, span: Span) -> Result<Answer, Reason> {
    let comparison = node::<ast::BinExpr>(source, span).ok_or(Reason::NoNode)?;
    let left = comparison.lhs().ok_or(Reason::NoNode)?;
    let right = comparison.rhs().ok_or(Reason::NoNode)?;
    if is_signum(sema, &left)? && is_signum(sema, &right)? {
        return Ok(Answer::FloatComparison(FloatComparison::Excluded));
    }
    if is_constant(sema, &left)? || is_constant(sema, &right)? {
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
    Ok(Answer::FloatComparison(comparison))
}

fn is_constant(sema: &Sema<'_>, expression: &ast::Expr) -> Result<bool, Reason> {
    match expression {
        ast::Expr::ParenExpr(paren) => {
            is_constant(sema, &paren.expr().ok_or(Reason::NoNode)?)
        },
        ast::Expr::Literal(_) => Ok(true),
        ast::Expr::PathExpr(path) => {
            let path = path.path().ok_or(Reason::NoNode)?;
            match sema.resolve_path(&path) {
                Some(PathResolution::Def(ModuleDef::Const(_) | ModuleDef::Static(_) | ModuleDef::Variant(_))) => Ok(true),
                Some(PathResolution::Local(_)) => Ok(false),
                Some(_) => Ok(false),
                None => Err(Reason::Unresolved),
            }
        },
        ast::Expr::PrefixExpr(prefix) => {
            is_constant(sema, &prefix.expr().ok_or(Reason::NoNode)?)
        },
        ast::Expr::BinExpr(binary) => {
            let left = binary.lhs().ok_or(Reason::NoNode)?;
            let right = binary.rhs().ok_or(Reason::NoNode)?;
            Ok(is_constant(sema, &left)? && is_constant(sema, &right)?)
        },
        _ => Ok(false),
    }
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
