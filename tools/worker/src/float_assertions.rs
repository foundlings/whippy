//! Compare written float assertions against the pinned Clippy rule's guards.
use ra_ap_hir::Type;
use ra_ap_ide_db::RootDatabase;
use ra_ap_syntax::ast;
use whippy_evidence::{Answer, FloatComparison, FloatConstValue, Reason, Type as EvidenceType};

use crate::{assertion_division::core_macro, extraction::Sema};

pub fn of(sema: &Sema<'_>, call: &ast::MacroCall) -> Result<Answer, Reason> {
    let Some(path) = call.path() else {
        return Err(Reason::NoNode);
    };
    let Some(name) = path.segment().and_then(|segment| segment.name_ref()) else {
        return Err(Reason::NoNode);
    };
    let name = name.text();
    if !matches!(name, "assert_eq" | "assert_ne") {
        return Ok(Answer::FloatComparison(FloatComparison::Excluded));
    }
    if !core_macro(sema, call, name).ok_or(Reason::Unresolved)? {
        return Ok(Answer::FloatComparison(FloatComparison::Excluded));
    }

    let Some((left, right)) = crate::equal_assertions::operands(sema, call, name) else {
        return Err(Reason::NoNode);
    };
    let left_shape = shape(sema, &left)?;
    let right_shape = shape(sema, &right)?;
    let left_value = crate::float_cmp_const::classify(sema, left.clone())?;
    let right_value = crate::float_cmp_const::classify(sema, right.clone())?;

    let comparison = match (left_shape, right_shape, left_value, right_value) {
        (Shape::Scalar, Shape::Scalar, FloatConstValue::NonzeroFinite, _)
        | (Shape::Scalar, Shape::Scalar, _, FloatConstValue::NonzeroFinite) => {
            FloatComparison::Scalar
        },
        (
            Shape::Array,
            Shape::Array,
            FloatConstValue::NonzeroArray,
            FloatConstValue::NonzeroArray,
        ) => FloatComparison::Array,
        _ => FloatComparison::Excluded,
    };
    Ok(Answer::FloatComparison(comparison))
}

#[derive(Clone, Copy)]
enum Shape {
    Scalar,
    Array,
    Other,
}

fn shape(sema: &Sema<'_>, expression: &ast::Expr) -> Result<Shape, Reason> {
    let ty: Type<'_> = sema
        .type_of_expr(expression)
        .ok_or(Reason::UnknownType)?
        .original;
    if ty.contains_unknown() {
        return Err(Reason::UnknownType);
    }
    let mut scalar = ty;
    while let Some((referent, _)) = scalar.as_reference() {
        scalar = referent;
    }
    if is_supported_float(sema.db, &scalar) {
        return Ok(Shape::Scalar);
    }
    if let Some((element, _)) = scalar.as_array(sema.db)
        && is_supported_float(sema.db, &element)
    {
        return Ok(Shape::Array);
    }
    Ok(Shape::Other)
}

fn is_supported_float(db: &RootDatabase, ty: &Type<'_>) -> bool {
    matches!(
        crate::types::convert(db, ty, 1),
        EvidenceType::Float(width) if matches!(width.as_str(), "f32" | "f64")
    )
}
