//! Attainable endpoints after standard integer min and clamp calls.
use crate::{cast_operand::peel, constant, definition::builtin_trait_method};
use ra_ap_hir::{PathResolution, Semantics};
use ra_ap_ide_db::RootDatabase;
use ra_ap_syntax::ast::{self, HasArgList, UnaryOp};
use std::ops::RangeInclusive;
use whippy_evidence::{Constant, Reason};

type Sema<'a> = Semantics<'a, RootDatabase>;
type Bounds = RangeInclusive<i128>;

fn bounds(sema: &Sema<'_>, expr: &ast::Expr) -> Result<Option<Bounds>, Reason> {
    let ty = sema.type_of_expr(expr).ok_or(Reason::UnknownType)?.original;
    let Some(kind) = ty.as_builtin() else {
        return Ok(None);
    };
    Ok(match kind.name().as_str() {
        "i8" => Some(i128::from(i8::MIN)..=i128::from(i8::MAX)),
        "i16" => Some(i128::from(i16::MIN)..=i128::from(i16::MAX)),
        "i32" => Some(i128::from(i32::MIN)..=i128::from(i32::MAX)),
        "i64" => Some(i128::from(i64::MIN)..=i128::from(i64::MAX)),
        "u8" => Some(0..=i128::from(u8::MAX)),
        "u16" => Some(0..=i128::from(u16::MAX)),
        "u32" => Some(0..=i128::from(u32::MAX)),
        "u64" => Some(0..=i128::from(u64::MAX)),
        _ => None,
    })
}

fn literal(sema: &Sema<'_>, expr: &ast::Expr, range: &Bounds) -> Result<Option<i128>, Reason> {
    if (matches!(expr, ast::Expr::Literal(_))
        || matches!(expr, ast::Expr::PrefixExpr(p) if p.op_kind() == Some(UnaryOp::Neg)
            && matches!(p.expr(), Some(ast::Expr::Literal(_)))))
        && let Constant::Integer(n) = constant::direct(sema, expr)?
        && range.contains(&n)
    {
        return Ok(Some(n));
    }
    Ok(None)
}

pub fn truncates(
    sema: &Sema<'_>,
    call: &ast::MethodCallExpr,
    cast: ast::CastExpr,
) -> Result<bool, Reason> {
    let receiver = peel(call.receiver().ok_or(Reason::NoNode)?)?;
    let Some(source) = bounds(sema, &receiver)? else {
        return Ok(false);
    };
    let Some(target) = bounds(sema, &ast::Expr::CastExpr(cast))? else {
        return Ok(false);
    };
    if (source.start() < &0) != (target.start() < &0) || source.end() <= target.end() {
        return Ok(false);
    }
    let method = sema.resolve_method_call(call).ok_or(Reason::Unresolved)?;
    if !builtin_trait_method(sema.db, method, "cmp::Ord") {
        return Ok(false);
    }
    let inputs = if let ast::Expr::PathExpr(path) = &receiver {
        if !matches!(sema.resolve_path(&path.path().ok_or(Reason::NoNode)?),
            Some(PathResolution::Local(local)) if local.is_param(sema.db))
        {
            return Ok(false);
        }
        [*source.start(), *source.end()]
    } else if let Some(value) = literal(sema, &receiver, &source)? {
        [value, value]
    } else {
        return Ok(false);
    };
    let mut args = call.arg_list().ok_or(Reason::NoNode)?.args();
    let mut next = || literal(sema, &peel(args.next().ok_or(Reason::NoNode)?)?, &source);
    let Some(first) = next()? else {
        return Ok(false);
    };
    let (low, high) = match method.name(sema.db).as_str() {
        "min" => (*source.start(), first),
        "clamp" => {
            let Some(last) = next()? else {
                return Ok(false);
            };
            (first, last)
        },
        _ => return Ok(false),
    };
    if low > high || args.next().is_some() {
        return Ok(false);
    }
    // Both operations are monotone, including when the input is a singleton.
    Ok(inputs
        .into_iter()
        .any(|n| !target.contains(&n.clamp(low, high))))
}
