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
    Ok(Answer::FloatConstValue(classify(sema, expression)?))
}

pub(crate) fn classify(
    sema: &Semantics<'_, RootDatabase>,
    expression: ast::Expr,
) -> Result<FloatConstValue, Reason> {
    let ast::Expr::PathExpr(path_expr) = expression else {
        return Ok(match scalar_value(sema, expression)? {
            FloatConstValue::NonzeroFinite => FloatConstValue::NotConstant,
            value => value,
        });
    };
    let Some(path) = path_expr.path() else {
        return Err(Reason::NoNode);
    };
    let Some(resolution) = sema.resolve_path(&path) else {
        return Err(Reason::Unresolved);
    };
    let PathResolution::Def(ModuleDef::Const(constant)) = resolution else {
        return Ok(FloatConstValue::NotConstant);
    };
    let name = constant.name(sema.db).ok_or(Reason::Unresolved)?;
    if matches!(name.as_str(), "INFINITY" | "NEG_INFINITY")
        && crate::epsilon::float_owner(sema, constant).is_some()
    {
        return Ok(FloatConstValue::Infinite);
    }
    let Some(declaration) = sema.source(constant) else {
        return Ok(FloatConstValue::Other);
    };
    let Some(initializer) = declaration.value.body() else {
        return Ok(FloatConstValue::Other);
    };
    classify_initializer(sema, initializer)
}

pub(crate) fn value_of_expression(
    sema: &Semantics<'_, RootDatabase>,
    expression: ast::Expr,
) -> Result<Answer, Reason> {
    let state = scalar_value(sema, expression)?;
    Ok(Answer::FloatConstValue(state))
}

fn classify_initializer(
    sema: &Semantics<'_, RootDatabase>,
    expression: ast::Expr,
) -> Result<FloatConstValue, Reason> {
    let ast::Expr::ArrayExpr(array) = &expression else {
        return scalar_value(sema, expression);
    };
    let Some(semantic_type) = sema.type_of_expr(&expression) else {
        return Err(Reason::UnknownType);
    };
    let Some((element_type, length)) = semantic_type.original.as_array(sema.db) else {
        return Ok(FloatConstValue::Other);
    };
    let state = match crate::types::convert(sema.db, &element_type, 1) {
        Type::Float(width) if width == "f32" => FloatConstValue::NonzeroF32Array(length),
        Type::Float(width) if width == "f64" => FloatConstValue::NonzeroF64Array(length),
        _ => return Ok(FloatConstValue::Other),
    };
    let ast::ArrayExprKind::ElementList(elements) = array.kind() else {
        return Ok(FloatConstValue::Other);
    };
    let mut has_nonzero_finite = false;
    for element in elements {
        match scalar_value(sema, element)? {
            FloatConstValue::NonzeroFinite => has_nonzero_finite = true,
            FloatConstValue::Zero | FloatConstValue::Infinite => {},
            _ => return Ok(FloatConstValue::Other),
        }
    }
    if has_nonzero_finite {
        Ok(state)
    } else {
        Ok(FloatConstValue::Other)
    }
}

fn scalar_value(
    sema: &Semantics<'_, RootDatabase>,
    expression: ast::Expr,
) -> Result<FloatConstValue, Reason> {
    if let ast::Expr::PathExpr(path) = &expression
        && let Some(PathResolution::Def(ModuleDef::Const(item))) =
            sema.resolve_path(&path.path().ok_or(Reason::NoNode)?)
        && item
            .name(sema.db)
            .is_some_and(|name| matches!(name.as_str(), "INFINITY" | "NEG_INFINITY"))
        && crate::epsilon::float_owner(sema, item).is_some()
    {
        return Ok(FloatConstValue::Infinite);
    }
    let Some(value) = literal_value(expression) else {
        return Ok(FloatConstValue::NotConstant);
    };
    let Some(semantic_type) = sema.type_of_expr(&value.0) else {
        return Err(Reason::UnknownType);
    };
    let Type::Float(width) = crate::types::convert(sema.db, &semantic_type.original, 1) else {
        return Ok(FloatConstValue::Other);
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
        _ => return Ok(FloatConstValue::Other),
    }
    .map_err(|_invalid| Reason::InvalidLiteral)?;
    Ok(state)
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
