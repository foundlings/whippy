use ra_ap_hir::{ModuleDef, PathResolution, Semantics};
use ra_ap_hir_def::nameres::crate_def_map;
use ra_ap_ide_db::RootDatabase;
use ra_ap_syntax::{AstNode, SourceFile, SyntaxNode, ast, ast::LiteralKind};
use whippy_evidence::{Answer, FloatAccuracy, Reason, Span};

pub(crate) type Sema<'db> = Semantics<'db, RootDatabase>;

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Precision {
    Single,
    Double,
}

pub fn check(
    sema: &Sema<'_>,
    source: &SourceFile,
    method: Span,
    form: FloatAccuracy,
) -> Result<Answer, Reason> {
    let call = crate::answer::node::<ast::MethodCallExpr>(source, method).ok_or(Reason::NoNode)?;
    let Some(precision) = primitive_precision(sema, &call)? else {
        return Ok(Answer::Holds(false));
    };
    let at = |span| {
        let operand = crate::answer::node::<ast::Expr>(source, span).ok_or(Reason::NoNode)?;
        is_one(sema, operand, precision, 8)
    };
    let valid = match form {
        FloatAccuracy::ExpMinusOne(operand) => at(operand)?,
        FloatAccuracy::LogOnePlus { left, right } => at(left)? || at(right)?,
        FloatAccuracy::Hypotenuse => crate::float_hypot::check(sema, &call)?,
    };
    Ok(Answer::Holds(valid))
}

pub(crate) fn primitive_precision(
    sema: &Sema<'_>,
    call: &ast::MethodCallExpr,
) -> Result<Option<Precision>, Reason> {
    let function = sema.resolve_method_call(call).ok_or(Reason::Unresolved)?;
    let receiver = call.receiver().ok_or(Reason::NoNode)?;
    let ty = sema
        .type_of_expr(&receiver)
        .ok_or(Reason::UnknownType)?
        .original;
    let Some(owner) = crate::string_facts::inherent_type(sema.db, function) else {
        return Ok(None);
    };
    if owner != ty {
        return Ok(None);
    }
    let Some(builtin) = owner.as_builtin() else {
        return Ok(None);
    };
    let precision = match builtin.name().as_str() {
        "f32" => Precision::Single,
        "f64" => Precision::Double,
        _ => return Ok(None),
    };
    Ok(standard_library(sema, call.syntax())?.then_some(precision))
}

pub(crate) fn standard_library(sema: &Sema<'_>, node: &SyntaxNode) -> Result<bool, Reason> {
    let scope = sema.scope(node).ok_or(Reason::Unresolved)?;
    Ok(!crate_def_map(sema.db, scope.krate().base()).is_no_std())
}

fn is_one(
    sema: &Sema<'_>,
    operand: ast::Expr,
    precision: Precision,
    depth: u8,
) -> Result<bool, Reason> {
    let Some(next) = depth.checked_sub(1) else {
        return Err(Reason::Unresolved);
    };
    let operand = crate::vector::unparen(operand).ok_or(Reason::NoNode)?;
    if let ast::Expr::PathExpr(path) = &operand
        && let Some(path) = path.path()
        && let Some(PathResolution::Def(ModuleDef::Const(constant))) = sema.resolve_path(&path)
        && let Some(constant) = sema.source(constant)
        && let Some(body) = constant.value.body()
    {
        return is_one(sema, body, precision, next);
    }
    let ast::Expr::Literal(literal) = operand else {
        return Ok(false);
    };
    Ok(match literal_number(&literal, precision)? {
        Some(Number::Single(value)) => value.to_bits() == 1.0_f32.to_bits(),
        Some(Number::Double(value)) => value.to_bits() == 1.0_f64.to_bits(),
        None => false,
    })
}

pub(crate) enum Number {
    Single(f32),
    Double(f64),
}

pub(crate) fn literal_number(
    literal: &ast::Literal,
    precision: Precision,
) -> Result<Option<Number>, Reason> {
    #[expect(
        clippy::wildcard_enum_match_arm,
        reason = "Only decimal floating-point spellings can represent the operand"
    )]
    let text = match literal.kind() {
        LiteralKind::FloatNumber(number) => number.value_string(),
        LiteralKind::IntNumber(number)
            if matches!(
                (precision, number.suffix()),
                (Precision::Single, Some("f32")) | (Precision::Double, Some("f64"))
            ) =>
        {
            number.value_string()
        },
        _ => return Ok(None),
    };
    match precision {
        Precision::Single => text.parse::<f32>().map(Number::Single),
        Precision::Double => text.parse::<f64>().map(Number::Double),
    }
    .map(Some)
    .map_err(|_invalid| Reason::InvalidLiteral)
}
