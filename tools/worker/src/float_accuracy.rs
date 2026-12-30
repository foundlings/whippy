use ra_ap_hir::{ModuleDef, PathResolution, Semantics};
use ra_ap_hir_def::nameres::crate_def_map;
use ra_ap_ide_db::RootDatabase;
use ra_ap_syntax::{AstNode, SourceFile, ast, ast::LiteralKind};
use whippy_evidence::{Answer, FloatAccuracy, Reason, Span};

type Sema<'db> = Semantics<'db, RootDatabase>;

#[derive(Clone, Copy)]
enum Precision {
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
    let function = sema.resolve_method_call(&call).ok_or(Reason::Unresolved)?;
    let receiver = call.receiver().ok_or(Reason::NoNode)?;
    let ty = sema
        .type_of_expr(&receiver)
        .ok_or(Reason::UnknownType)?
        .original;
    let Some(owner) = crate::string_facts::inherent_type(sema.db, function) else {
        return Ok(Answer::Holds(false));
    };
    if owner != ty {
        return Ok(Answer::Holds(false));
    }
    let Some(builtin) = owner.as_builtin() else {
        return Ok(Answer::Holds(false));
    };
    let precision = match builtin.name().as_str() {
        "f32" => Precision::Single,
        "f64" => Precision::Double,
        _ => return Ok(Answer::Holds(false)),
    };
    let scope = sema.scope(call.syntax()).ok_or(Reason::Unresolved)?;
    if crate_def_map(sema.db, scope.krate().base()).is_no_std() {
        return Ok(Answer::Holds(false));
    }
    let at = |span| {
        let operand = crate::answer::node::<ast::Expr>(source, span).ok_or(Reason::NoNode)?;
        is_one(sema, operand, precision, 8)
    };
    let valid = match form {
        FloatAccuracy::ExpMinusOne(operand) => at(operand)?,
        FloatAccuracy::LogOnePlus { left, right } => at(left)? || at(right)?,
    };
    Ok(Answer::Holds(valid))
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
    #[expect(
        clippy::wildcard_enum_match_arm,
        reason = "Only decimal floating-point spellings can represent the required operand"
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
        _ => return Ok(false),
    };
    match precision {
        Precision::Single => text
            .parse::<f32>()
            .map(|value| value.to_bits() == 1.0_f32.to_bits()),
        Precision::Double => text
            .parse::<f64>()
            .map(|value| value.to_bits() == 1.0_f64.to_bits()),
    }
    .map_err(|_invalid| Reason::InvalidLiteral)
}
