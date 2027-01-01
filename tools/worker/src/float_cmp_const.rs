use ra_ap_hir::{ModuleDef, PathResolution, Semantics};
use ra_ap_ide_db::RootDatabase;
use ra_ap_syntax::{SourceFile, ast};
use whippy_evidence::{Answer, FloatConstValue, Reason, Span, Type};

pub fn value(
    sema: &Semantics<'_, RootDatabase>,
    source: &SourceFile,
    span: Span,
) -> Result<Answer, Reason> {
    let expression = crate::answer::node::<ast::Expr>(source, span).ok_or(Reason::NoNode)?;
    let ast::Expr::PathExpr(path_expr) = expression else {
        return match value_of_expression(sema, expression)? {
            Answer::FloatConstValue(FloatConstValue::NonzeroFinite) => {
                Ok(Answer::FloatConstValue(FloatConstValue::NotConstant))
            },
            other => Ok(other),
        };
    };
    let Some(path) = path_expr.path() else {
        return Err(Reason::NoNode);
    };
    let Some(resolution) = sema.resolve_path(&path) else {
        return Err(Reason::Unresolved);
    };
    let PathResolution::Def(ModuleDef::Const(constant)) = resolution else {
        return Ok(Answer::FloatConstValue(FloatConstValue::NotConstant));
    };
    let name = constant.name(sema.db).ok_or(Reason::Unresolved)?;
    if matches!(name.as_str(), "INFINITY" | "NEG_INFINITY")
        && crate::epsilon::float_owner(sema, constant).is_some()
    {
        return Ok(Answer::FloatConstValue(FloatConstValue::Infinite));
    }
    let Some(declaration) = sema.source(constant) else {
        return Ok(Answer::FloatConstValue(FloatConstValue::Other));
    };
    let Some(initializer) = declaration.value.body() else {
        return Ok(Answer::FloatConstValue(FloatConstValue::Other));
    };
    value_of_expression(sema, initializer)
}

pub(crate) fn value_of_expression(
    sema: &Semantics<'_, RootDatabase>,
    expression: ast::Expr,
) -> Result<Answer, Reason> {
    let Some(value) = literal_value(expression) else {
        return Ok(Answer::FloatConstValue(FloatConstValue::NotConstant));
    };
    let Some(semantic_type) = sema.type_of_expr(&value.0) else {
        return Err(Reason::UnknownType);
    };
    let Type::Float(width) = crate::types::convert(sema.db, &semantic_type.original, 1) else {
        return Ok(Answer::FloatConstValue(FloatConstValue::Other));
    };
    let state = match width.as_str() {
        "f32" => value.1.parse::<f32>().map(|number| {
            if number == 0.0 {
                FloatConstValue::Zero
            } else if number.is_infinite() {
                FloatConstValue::Infinite
            } else if number.is_finite() {
                FloatConstValue::NonzeroFinite
            } else {
                FloatConstValue::Other
            }
        }),
        "f64" => value.1.parse::<f64>().map(|number| {
            if number == 0.0 {
                FloatConstValue::Zero
            } else if number.is_infinite() {
                FloatConstValue::Infinite
            } else if number.is_finite() {
                FloatConstValue::NonzeroFinite
            } else {
                FloatConstValue::Other
            }
        }),
        _ => return Ok(Answer::FloatConstValue(FloatConstValue::Other)),
    }
    .map_err(|_invalid| Reason::InvalidLiteral)?;
    Ok(Answer::FloatConstValue(state))
}

fn literal_value(mut expression: ast::Expr) -> Option<(ast::Expr, String)> {
    while let ast::Expr::ParenExpr(paren) = expression {
        expression = paren.expr()?;
    }
    let mut negative = false;
    if let ast::Expr::PrefixExpr(prefix) = expression {
        if prefix.op_kind()? != ast::UnaryOp::Neg {
            return None;
        }
        negative = true;
        expression = prefix.expr()?;
        while let ast::Expr::ParenExpr(paren) = expression {
            expression = paren.expr()?;
        }
    }
    let ast::Expr::Literal(literal) = &expression else {
        return None;
    };
    let value = match literal.kind() {
        ast::LiteralKind::FloatNumber(number) => number.value_string(),
        ast::LiteralKind::IntNumber(number) => number.value_string(),
        _ => return None,
    };
    Some((
        expression,
        if negative { format!("-{value}") } else { value },
    ))
}
