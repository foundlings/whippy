//! Resolve primitive clamp bounds at the input's precision.
use ra_ap_hir::{ModuleDef, PathResolution};
use ra_ap_syntax::{
    SourceFile,
    ast::{self, Expr, HasArgList},
};
use whippy_evidence::{Answer, ClampOrder, FloatClamp, Reason, Span};
use crate::{
    answer::node,
    float_accuracy::{Precision, Sema},
    float_power::{number, ConstantSources},
    vector::unparen,
};

pub fn check(
    sema: &Sema<'_>,
    source: &SourceFile,
    span: Span,
    form: FloatClamp,
) -> Result<Answer, Reason> {
    let rejected = Answer::FloatClamp(ClampOrder::Rejected);
    let expr = node::<Expr>(source, span).ok_or(Reason::NoNode)?;
    let ty = sema
        .type_of_expr(&expr)
        .ok_or(Reason::UnknownType)?
        .original;
    let Some(builtin) = ty.as_builtin() else {
        return Ok(rejected);
    };
    let precision = match builtin.name().as_str() {
        "f32" => Precision::Single,
        "f64" => Precision::Double,
        _ => return Ok(rejected),
    };
    let read = |expr| number(sema, expr, precision, ConstantSources::Resolved, 8);
    let (lower, upper) = match form {
        FloatClamp::Branch { lower, upper } => {
            let get = |span| read(node::<Expr>(source, span).ok_or(Reason::NoNode)?);
            (get(lower)?, get(upper)?)
        },
        FloatClamp::Calls => {
            let Expr::CallExpr(outer) = expr else {
                return Err(Reason::NoNode);
            };
            let Some(direction) = operation(sema, &outer)? else {
                return Ok(rejected);
            };
            let (a, b) = pair(&outer)?;
            let (inner, limit) = match (a, b) {
                (Expr::CallExpr(inner), limit) | (limit, Expr::CallExpr(inner)) => (inner, limit),
                _ => return Ok(rejected),
            };
            let Some(op) = operation(sema, &inner)? else {
                return Ok(rejected);
            };
            if direction == op {
                return Ok(rejected);
            }
            let (a, b) = pair(&inner)?;
            let inner_limit = match (read(a.clone())?, read(b.clone())?) {
                (Some(value), None) if local(sema, b) => Some(value),
                (None, Some(value)) if local(sema, a) => Some(value),
                _ => return Ok(rejected),
            };
            match direction {
                Operation::Min => (inner_limit, read(limit)?),
                Operation::Max => (read(limit)?, inner_limit),
            }
        },
    };
    let (Some(lower), Some(upper)) = (lower, upper) else {
        return Ok(rejected);
    };
    Ok(Answer::FloatClamp(
        match lower.value().partial_cmp(&upper.value()) {
            Some(std::cmp::Ordering::Less) => ClampOrder::Increasing,
            Some(std::cmp::Ordering::Equal) => ClampOrder::Equal,
            Some(std::cmp::Ordering::Greater) | None => ClampOrder::Rejected,
        },
    ))
}

fn local(sema: &Sema<'_>, expr: Expr) -> bool {
    matches!(expr, Expr::PathExpr(path) if matches!(path.path().and_then(|p| sema.resolve_path(&p)),Some(PathResolution::Local(_))))
}

fn pair(call: &ast::CallExpr) -> Result<(Expr, Expr), Reason> {
    let args = call.arg_list().ok_or(Reason::NoNode)?;
    let mut args = args.args();
    let a = unparen(args.next().ok_or(Reason::NoNode)?).ok_or(Reason::NoNode)?;
    let b = unparen(args.next().ok_or(Reason::NoNode)?).ok_or(Reason::NoNode)?;
    if args.next().is_some() {
        return Err(Reason::NoNode);
    }
    Ok((a, b))
}

#[derive(PartialEq, Eq)]
enum Operation {
    Min,
    Max,
}

fn operation(sema: &Sema<'_>, call: &ast::CallExpr) -> Result<Option<Operation>, Reason> {
    let Some(Expr::PathExpr(path)) = call.expr() else {
        return Ok(None);
    };
    let PathResolution::Def(ModuleDef::Function(function)) = sema
        .resolve_path(&path.path().ok_or(Reason::NoNode)?)
        .ok_or(Reason::Unresolved)?
    else {
        return Ok(None);
    };
    let Some(owner) = crate::string_facts::inherent_type(sema.db, function) else {
        return Ok(None);
    };
    if !owner
        .as_builtin()
        .is_some_and(|ty| matches!(ty.name().as_str(), "f32" | "f64"))
    {
        return Ok(None);
    }
    Ok(match function.name(sema.db).as_str() {
        "min" => Some(Operation::Min),
        "max" => Some(Operation::Max),
        _ => None,
    })
}
