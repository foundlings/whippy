use ra_ap_hir::{ModuleDef, PathResolution};
use ra_ap_syntax::{SourceFile, ast};
use whippy_evidence::{Answer, Reason, Span};
use crate::float_accuracy::Sema;

pub fn check(sema: &Sema<'_>, source: &SourceFile, span: Span) -> Result<Answer, Reason> {
    let expression = crate::answer::node::<ast::BinExpr>(source, span).ok_or(Reason::NoNode)?;
    let Some(ast::Expr::BinExpr(product)) = expression.lhs() else {
        return Err(Reason::NoNode);
    };
    let value = product.lhs().ok_or(Reason::NoNode)?;
    let multiplier = product.rhs().ok_or(Reason::NoNode)?;
    let divisor = expression.rhs().ok_or(Reason::NoNode)?;
    for operand in [&value, &multiplier, &divisor] {
        let ty = sema
            .type_of_expr(operand)
            .ok_or(Reason::UnknownType)?
            .original;
        if ty.is_unknown() {
            return Err(Reason::UnknownType);
        }
        if !ty.is_float() {
            return Ok(Answer::Holds(false));
        }
    }
    let (path, literal) = match (multiplier, divisor) {
        (ast::Expr::PathExpr(path), ast::Expr::Literal(literal))
        | (ast::Expr::Literal(literal), ast::Expr::PathExpr(path)) => (path, literal),
        _ => return Ok(Answer::Holds(false)),
    };
    let n = match literal.kind() {
        ast::LiteralKind::FloatNumber(number) => number.split_into_parts().0.replace('_', ""),
        ast::LiteralKind::IntNumber(number) if matches!(number.suffix(), Some("f32" | "f64")) => {
            number.value_string()
        },
        _ => return Ok(Answer::Holds(false)),
    };
    let Some(PathResolution::Def(definition @ ModuleDef::Const(_))) =
        sema.resolve_path(&path.path().ok_or(Reason::NoNode)?)
    else {
        return Err(Reason::Unresolved);
    };
    let Some(path) = crate::definition::builtin_path(sema.db, definition) else {
        return Ok(Answer::Holds(false));
    };
    let exact = if path.ends_with("f32::consts::PI") {
        n.parse::<f32>()
            .is_ok_and(|v| v.to_bits() == 180f32.to_bits())
    } else if path.ends_with("f64::consts::PI") {
        n.parse::<f64>()
            .is_ok_and(|v| v.to_bits() == 180f64.to_bits())
    } else {
        false
    };
    Ok(Answer::Holds(exact))
}
