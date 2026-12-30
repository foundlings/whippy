use ra_ap_hir::{ModuleDef, PathResolution, Semantics};
use ra_ap_ide_db::RootDatabase;
use ra_ap_syntax::{
    AstNode, SourceFile,
    ast::{self, ArithOp, BinaryOp, Expr},
};
use whippy_evidence::{Answer, Reason, Span};

fn path(mut expression: Expr) -> Result<ast::PathExpr, Reason> {
    while let Expr::ParenExpr(paren) = expression {
        expression = paren.expr().ok_or(Reason::NoNode)?;
    }
    let Expr::PathExpr(path) = expression else {
        return Err(Reason::NoNode);
    };
    Ok(path)
}

pub fn of(
    sema: &Semantics<'_, RootDatabase>,
    source: &SourceFile,
    span: Span,
) -> Result<Answer, Reason> {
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
    let lhs = path(expression.lhs().ok_or(Reason::NoNode)?)?;
    let rhs = path(expression.rhs().ok_or(Reason::NoNode)?)?;
    if !same_place(sema, &lhs, &rhs)? {
        return Ok(Answer::Holds(false));
    }

    let ty = sema
        .type_of_expr(&lhs.into())
        .ok_or(Reason::UnknownType)?
        .original
        .strip_references();
    if ty.is_unknown() {
        return Err(Reason::UnknownType);
    }
    let Some(builtin) = ty.as_builtin() else {
        return Ok(Answer::Holds(false));
    };
    let supported = match expression.op_kind().ok_or(Reason::NoNode)? {
        BinaryOp::CmpOp(_) => true,
        BinaryOp::LogicOp(_) => builtin.name().as_str() == "bool",
        BinaryOp::ArithOp(ArithOp::BitAnd | ArithOp::BitOr | ArithOp::BitXor) => {
            ty.is_int_or_uint() || builtin.name().as_str() == "bool"
        },
        BinaryOp::ArithOp(ArithOp::Sub | ArithOp::Div) => ty.is_int_or_uint() || builtin.is_float(),
        BinaryOp::Assignment { .. }
        | BinaryOp::ArithOp(
            ArithOp::Add | ArithOp::Mul | ArithOp::Rem | ArithOp::Shl | ArithOp::Shr,
        ) => false,
    };
    Ok(Answer::Holds(supported))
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
