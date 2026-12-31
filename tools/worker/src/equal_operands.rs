use ra_ap_hir::{ModuleDef, PathResolution, Semantics};
use ra_ap_ide_db::RootDatabase;
use ra_ap_syntax::{
    AstNode, SourceFile,
    ast::{self, ArithOp, BinaryOp, CmpOp, Expr, Ordering},
};
use whippy_evidence::{Answer, Reason, Span};

fn unparen(mut expression: Expr) -> Result<Expr, Reason> {
    while let Expr::ParenExpr(paren) = expression {
        expression = paren.expr().ok_or(Reason::NoNode)?;
    }
    Ok(expression)
}

pub fn of(
    sema: &Semantics<'_, RootDatabase>,
    source: &SourceFile,
    span: Span,
) -> Result<Answer, Reason> {
    if let Some(call) = crate::answer::node::<ast::MacroCall>(source, span) {
        return crate::equal_assertions::of(sema, &call);
    }
    let expression = crate::answer::node::<ast::BinExpr>(source, span).ok_or(Reason::NoNode)?;
    if expression
        .syntax()
        .ancestors()
        .filter_map(ast::Fn::cast)
        .filter_map(|function| sema.to_fn_def(&function))
        .any(|function| function.is_test(sema.db))
    {
        return Ok(Answer::Holds(false));
    }
    let lhs = unparen(expression.lhs().ok_or(Reason::NoNode)?)?;
    let rhs = unparen(expression.rhs().ok_or(Reason::NoNode)?)?;
    let ty = sema
        .type_of_expr(&lhs)
        .ok_or(Reason::UnknownType)?
        .original
        .strip_references();
    if ty.contains_unknown() {
        return Err(Reason::UnknownType);
    }
    let builtin = ty.as_builtin();
    let supported = match expression.op_kind().ok_or(Reason::NoNode)? {
        BinaryOp::CmpOp(_) => true,
        BinaryOp::LogicOp(_) => builtin.is_some_and(|kind| kind.name().as_str() == "bool"),
        BinaryOp::ArithOp(ArithOp::BitAnd | ArithOp::BitOr | ArithOp::BitXor) => {
            ty.is_int_or_uint() || builtin.is_some_and(|kind| kind.name().as_str() == "bool")
        },
        BinaryOp::ArithOp(ArithOp::Sub | ArithOp::Div) => {
            ty.is_int_or_uint() || builtin.is_some_and(|kind| kind.is_float())
        },
        BinaryOp::Assignment { .. }
        | BinaryOp::ArithOp(
            ArithOp::Add | ArithOp::Mul | ArithOp::Rem | ArithOp::Shl | ArithOp::Shr,
        ) => false,
    };
    Ok(Answer::Holds(
        supported && equivalent(sema, lhs, rhs, &mut 128)?,
    ))
}

fn integer_syntax(expr: &Expr, depth: u8) -> bool {
    let Some(next) = depth.checked_sub(1) else {
        return false;
    };
    #[expect(
        clippy::wildcard_enum_match_arm,
        reason = "Other expressions lack a supported integer syntax shape"
    )]
    match expr {
        Expr::Literal(literal) => matches!(literal.kind(), ast::LiteralKind::IntNumber(_)),
        Expr::ParenExpr(paren) => paren
            .expr()
            .is_some_and(|inner| integer_syntax(&inner, next)),
        Expr::CastExpr(cast) => cast
            .expr()
            .is_some_and(|inner| integer_syntax(&inner, next)),
        Expr::PrefixExpr(prefix) => {
            prefix.op_kind() == Some(ast::UnaryOp::Neg)
                && prefix
                    .expr()
                    .is_some_and(|inner| integer_syntax(&inner, next))
        },
        Expr::BinExpr(binary) => {
            matches!(binary.op_kind(), Some(BinaryOp::ArithOp(_)))
                && binary.lhs().zip(binary.rhs()).is_some_and(|(lhs, rhs)| {
                    integer_syntax(&lhs, next) && integer_syntax(&rhs, next)
                })
        },
        _ => false,
    }
}

pub(crate) fn equivalent(
    sema: &Semantics<'_, RootDatabase>,
    lhs: Expr,
    rhs: Expr,
    fuel: &mut u16,
) -> Result<bool, Reason> {
    let Some(remaining) = fuel.checked_sub(1) else {
        return Ok(false);
    };
    *fuel = remaining;
    let lhs = unparen(lhs)?;
    let rhs = unparen(rhs)?;
    if lhs.syntax().kind() != rhs.syntax().kind()
        || matches!(
            lhs,
            Expr::BinExpr(_) | Expr::CastExpr(_) | Expr::PrefixExpr(_)
        )
    {
        let lhs_integer = integer_syntax(&lhs, 8);
        let rhs_integer = integer_syntax(&rhs, 8);
        if lhs_integer && rhs_integer {
            let left = crate::constant::closed_integer(sema, &lhs, 8)?;
            let right = crate::constant::closed_integer(sema, &rhs, 8)?;
            return Ok(left.is_some() && left == right);
        }
    }
    match (lhs, rhs) {
        (Expr::PathExpr(lhs), Expr::PathExpr(rhs)) => same_place(sema, &lhs, &rhs),
        (Expr::Literal(lhs), Expr::Literal(rhs)) => Ok(lhs.syntax().text() == rhs.syntax().text()),
        (Expr::FieldExpr(lhs), Expr::FieldExpr(rhs)) => {
            let same_field = lhs
                .name_ref()
                .zip(rhs.name_ref())
                .is_some_and(|(left, right)| left.text() == right.text());
            if !same_field {
                return Ok(false);
            }
            equivalent(
                sema,
                lhs.expr().ok_or(Reason::NoNode)?,
                rhs.expr().ok_or(Reason::NoNode)?,
                fuel,
            )
        },
        (Expr::BinExpr(lhs), Expr::BinExpr(rhs)) => binary(sema, &lhs, &rhs, fuel),
        (Expr::TupleExpr(lhs), Expr::TupleExpr(rhs)) => {
            sequence(sema, lhs.fields(), rhs.fields(), fuel)
        },
        (Expr::ArrayExpr(lhs), Expr::ArrayExpr(rhs)) => {
            let (ast::ArrayExprKind::ElementList(lhs), ast::ArrayExprKind::ElementList(rhs)) =
                (lhs.kind(), rhs.kind())
            else {
                return Ok(false);
            };
            sequence(sema, lhs, rhs, fuel)
        },
        _ => Ok(false),
    }
}

fn sequence(
    sema: &Semantics<'_, RootDatabase>,
    mut lhs: impl Iterator<Item = Expr>,
    mut rhs: impl Iterator<Item = Expr>,
    fuel: &mut u16,
) -> Result<bool, Reason> {
    loop {
        match (lhs.next(), rhs.next()) {
            (None, None) => return Ok(true),
            (Some(lhs), Some(rhs)) => {
                if !equivalent(sema, lhs, rhs, fuel)? {
                    return Ok(false);
                }
            },
            _ => return Ok(false),
        }
    }
}

pub(crate) fn reverse(operator: CmpOp) -> CmpOp {
    match operator {
        equals @ CmpOp::Eq { .. } => equals,
        CmpOp::Ord { ordering, strict } => CmpOp::Ord {
            ordering: match ordering {
                Ordering::Less => Ordering::Greater,
                Ordering::Greater => Ordering::Less,
            },
            strict,
        },
    }
}

fn binary(
    sema: &Semantics<'_, RootDatabase>,
    lhs: &ast::BinExpr,
    rhs: &ast::BinExpr,
    fuel: &mut u16,
) -> Result<bool, Reason> {
    let left_op = lhs.op_kind().ok_or(Reason::NoNode)?;
    let right_op = rhs.op_kind().ok_or(Reason::NoNode)?;
    if matches!(left_op, BinaryOp::Assignment { .. }) {
        return Ok(false);
    }
    let a = lhs.lhs().ok_or(Reason::NoNode)?;
    let b = lhs.rhs().ok_or(Reason::NoNode)?;
    let c = rhs.lhs().ok_or(Reason::NoNode)?;
    let d = rhs.rhs().ok_or(Reason::NoNode)?;
    if left_op == right_op
        && equivalent(sema, a.clone(), c.clone(), fuel)?
        && equivalent(sema, b.clone(), d.clone(), fuel)?
    {
        return Ok(true);
    }
    if let (BinaryOp::CmpOp(left), BinaryOp::CmpOp(right)) = (left_op, right_op)
        && reverse(left) == right
    {
        return Ok(equivalent(sema, a, d, fuel)? && equivalent(sema, b, c, fuel)?);
    }
    Ok(false)
}

pub(crate) fn same_place(
    sema: &Semantics<'_, RootDatabase>,
    lhs: &ast::PathExpr,
    rhs: &ast::PathExpr,
) -> Result<bool, Reason> {
    let left = sema
        .resolve_path(&lhs.path().ok_or(Reason::NoNode)?)
        .ok_or(Reason::Unresolved)?;
    let right = sema
        .resolve_path(&rhs.path().ok_or(Reason::NoNode)?)
        .ok_or(Reason::Unresolved)?;
    Ok(
        matches!((&left, &right), (PathResolution::Local(a), PathResolution::Local(b)) if a == b)
            || matches!((&left, &right), (PathResolution::Def(ModuleDef::Const(a)), PathResolution::Def(ModuleDef::Const(b))) if a == b)
            || matches!((&left, &right), (PathResolution::Def(ModuleDef::Static(a)), PathResolution::Def(ModuleDef::Static(b))) if a == b && !a.is_mut(sema.db)),
    )
}
