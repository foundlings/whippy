//! Identify written integer operands and bounded unsigned reductions.
use crate::{answer::node, constant::initializer};
use ra_ap_hir::{PathResolution, Semantics};
use ra_ap_ide_db::RootDatabase;
use ra_ap_syntax::{
    AstNode, SourceFile, ast,
    ast::{ArithOp, BinaryOp, HasArgList, UnaryOp},
};
use whippy_evidence::{Answer, Reason, Span, UnsignedWidth};

type Sema<'a> = Semantics<'a, RootDatabase>;

pub(crate) fn peel(mut expr: ast::Expr) -> Result<ast::Expr, Reason> {
    while let ast::Expr::ParenExpr(paren) = expr {
        expr = paren.expr().ok_or(Reason::NoNode)?;
    }
    Ok(expr)
}

fn written(expr: &ast::Expr) -> bool {
    matches!(
        expr,
        ast::Expr::Literal(_)
            | ast::Expr::PathExpr(_)
            | ast::Expr::CastExpr(_)
            | ast::Expr::CallExpr(_)
            | ast::Expr::MethodCallExpr(_)
            | ast::Expr::MacroExpr(_)
    ) || matches!(
        expr,
        ast::Expr::PrefixExpr(prefix)
            if prefix.op_kind() == Some(UnaryOp::Neg)
                && matches!(prefix.expr(), Some(ast::Expr::Literal(_)))
    )
}

fn supported(sema: &Sema<'_>, mut expr: ast::Expr) -> Result<bool, Reason> {
    // Bound the work for long binding, cast and macro chains.
    for _ in 0..32_u8 {
        expr = peel(expr)?;
        if let ast::Expr::PathExpr(path) = expr {
            let path = path.path().ok_or(Reason::NoNode)?;
            let resolution = sema.resolve_path(&path).ok_or(Reason::Unresolved)?;
            if let PathResolution::Local(local) = resolution
                && let Some(init) = initializer(sema, local)
            {
                expr = init;
            } else {
                return Ok(true);
            }
        } else if let ast::Expr::CastExpr(cast) = expr {
            expr = cast.expr().ok_or(Reason::NoNode)?;
        } else if let ast::Expr::BlockExpr(block) = expr {
            let Some(tail) = block.tail_expr() else {
                return Ok(false);
            };
            expr = tail;
        } else if let ast::Expr::BinExpr(binary) = expr {
            return Ok(!matches!(
                binary.op_kind().ok_or(Reason::NoNode)?,
                BinaryOp::ArithOp(ArithOp::Div | ArithOp::Rem | ArithOp::BitAnd | ArithOp::Shr)
            ));
        } else if let ast::Expr::MethodCallExpr(call) = expr {
            let name = call.name_ref().ok_or(Reason::NoNode)?;
            let arguments = call.arg_list().ok_or(Reason::NoNode)?.args().count();
            if matches!(
                (name.text(), arguments),
                ("signum", 0) | ("min", 1) | ("clamp", 2)
            ) {
                return Ok(false);
            }
            if arguments != 1 {
                return Ok(true);
            }
            expr = call.receiver().ok_or(Reason::NoNode)?;
        } else if let ast::Expr::MacroExpr(macro_expr) = expr {
            let call = macro_expr.macro_call().ok_or(Reason::NoNode)?;
            let item = sema.resolve_macro_call(&call).ok_or(Reason::Unresolved)?;
            if item.is_proc_macro() {
                return Ok(false);
            }
            let expansion = sema.expand_macro_call(&call).ok_or(Reason::Unresolved)?;
            let Some(expanded) = ast::Expr::cast(expansion.value) else {
                return Ok(false);
            };
            expr = expanded;
        } else {
            return Ok(true);
        }
    }
    Ok(false)
}

// For an unrestricted unsigned parameter these maxima are attainable.
// A nested operation or initialized local may already have a tighter bound.
fn reduction(sema: &Sema<'_>, binary: &ast::BinExpr, cast: ast::CastExpr) -> Result<bool, Reason> {
    let Some(BinaryOp::ArithOp(
        op @ (ArithOp::Div | ArithOp::Rem | ArithOp::Shr | ArithOp::BitAnd),
    )) = binary.op_kind()
    else {
        return Ok(false);
    };
    let left = peel(binary.lhs().ok_or(Reason::NoNode)?)?;
    let ast::Expr::PathExpr(path) = &left else {
        return Ok(false);
    };
    let Some(PathResolution::Local(local)) = sema.resolve_path(&path.path().ok_or(Reason::NoNode)?)
    else {
        return Ok(false);
    };
    if !local.is_param(sema.db) {
        return Ok(false);
    }
    let width = |expr| {
        let ty = sema.type_of_expr(expr).ok_or(Reason::UnknownType)?.original;
        Ok(ty
            .as_builtin()
            .and_then(|kind| UnsignedWidth::named(kind.name().as_str())))
    };
    let (Some(source), Some(target)) = (width(&left)?, width(&ast::Expr::CastExpr(cast))?) else {
        return Ok(false);
    };
    let ast::Expr::Literal(literal) = peel(binary.rhs().ok_or(Reason::NoNode)?)? else {
        return Ok(false);
    };
    let ast::LiteralKind::IntNumber(number) = literal.kind() else {
        return Ok(false);
    };
    let operand = number.value().map_err(|_invalid| Reason::InvalidLiteral)?;
    let max = source.maximum();
    if op != ArithOp::Shr && operand > max {
        return Err(Reason::InvalidLiteral);
    }
    let bound = match op {
        ArithOp::Div => max.checked_div(operand),
        ArithOp::Rem => operand.checked_sub(1),
        ArithOp::BitAnd => Some(max & operand),
        ArithOp::Shr => {
            max.checked_shr(u32::try_from(operand).map_err(|_too_large| Reason::InvalidLiteral)?)
        },
        ArithOp::Add
        | ArithOp::Mul
        | ArithOp::Sub
        | ArithOp::Shl
        | ArithOp::BitXor
        | ArithOp::BitOr => None,
    };
    Ok(bound.is_some_and(|value| value > target.maximum()))
}

pub fn of(sema: &Sema<'_>, source: &SourceFile, span: Span) -> Result<Answer, Reason> {
    let expr = node::<ast::Expr>(source, span).ok_or(Reason::NoNode)?;
    let cast = expr.syntax().parent().and_then(ast::CastExpr::cast);
    let expr = peel(expr)?;
    if let Some(cast) = cast {
        if let ast::Expr::BinExpr(binary) = &expr {
            return reduction(sema, binary, cast).map(Answer::Holds);
        }
        if let ast::Expr::MethodCallExpr(call) = &expr
            && call
                .name_ref()
                .is_some_and(|name| matches!(name.text(), "min" | "clamp"))
        {
            return crate::cast_limits::truncates(sema, call, cast).map(Answer::Holds);
        }
    }
    let ty = sema
        .type_of_expr(&expr)
        .ok_or(Reason::UnknownType)?
        .original;
    Ok(Answer::Holds(
        ty.is_int_or_uint() && written(&expr) && supported(sema, expr)?,
    ))
}
