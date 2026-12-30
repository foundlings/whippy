//! Prove that a bounded loop copies contiguous elements of standard collections.
use crate::{
    answer::node,
    extraction::{self, Sema},
};
use ra_ap_hir::{Local, ModuleDef, PathResolution};
use ra_ap_syntax::{
    SourceFile, ast,
    ast::{HasArgList, HasLoopBody},
};
use whippy_evidence::{Answer, Reason, Span};

fn offset(sema: &Sema<'_>, expr: ast::Expr, binding: Local<'_>) -> Option<bool> {
    let expr = extraction::ungroup(expr)?;
    if let ast::Expr::Literal(literal) = expr {
        return Some(matches!(literal.kind(), ast::LiteralKind::IntNumber(_)));
    }
    let ast::Expr::PathExpr(path) = expr else {
        return Some(false);
    };
    match sema.resolve_path(&path.path()?)? {
        PathResolution::Local(local) => Some(local != binding),
        PathResolution::Def(ModuleDef::Const(_)) => Some(true),
        _ => Some(false),
    }
}

fn advances(sema: &Sema<'_>, expr: ast::Expr, binding: Local<'_>) -> Option<bool> {
    let expr = extraction::ungroup(expr)?;
    let ast::Expr::BinExpr(binary) = expr else {
        return Some(extraction::local(sema, expr) == Some(binding));
    };
    let lhs = binary.lhs()?;
    let rhs = binary.rhs()?;
    let left_binding = extraction::local(sema, lhs.clone()) == Some(binding);
    let right_binding = extraction::local(sema, rhs.clone()) == Some(binding);
    match binary.op_kind()? {
        ast::BinaryOp::ArithOp(ast::ArithOp::Add | ast::ArithOp::Sub) if left_binding => {
            offset(sema, rhs, binding)
        },
        ast::BinaryOp::ArithOp(ast::ArithOp::Add) if right_binding => offset(sema, lhs, binding),
        _ => Some(false),
    }
}

fn stable_base(sema: &Sema<'_>, expr: ast::Expr, binding: Local<'_>) -> Option<bool> {
    let expr = extraction::ungroup(expr)?;
    match expr {
        ast::Expr::PathExpr(path) => {
            let path = path.path()?;
            match sema.resolve_path(&path)? {
                PathResolution::Local(local) => Some(local != binding),
                PathResolution::Def(ModuleDef::Const(_) | ModuleDef::Static(_)) => Some(true),
                _ => Some(false),
            }
        },
        ast::Expr::IndexExpr(index) => Some(
            stable_base(sema, index.base()?, binding)? && offset(sema, index.index()?, binding)?,
        ),
        _ => Some(false),
    }
}

fn is_slice_like(sema: &Sema<'_>, expr: &ast::Expr) -> Option<bool> {
    let ty = sema.type_of_expr(expr)?.original.strip_references();
    Some(
        ty.is_slice()
            || ty.is_array()
            || ty.as_adt().is_some_and(|adt| {
                crate::definition::builtin_path(sema.db, ModuleDef::Adt(adt)).as_deref()
                    == Some("vec::Vec")
            }),
    )
}

fn indexed_value(sema: &Sema<'_>, expr: ast::Expr) -> Option<ast::IndexExpr> {
    let expr = extraction::ungroup(expr)?;
    if let ast::Expr::MethodCallExpr(call) = expr {
        if call.name_ref()?.text() != "clone" || call.arg_list()?.args().next().is_some() {
            return None;
        }
        let method = sema.resolve_method_call(&call)?;
        if !crate::definition::builtin_trait_method(sema.db, method, "clone::Clone") {
            return None;
        }
        return match extraction::ungroup(call.receiver()?)? {
            ast::Expr::IndexExpr(index) => Some(index),
            _ => None,
        };
    }
    match expr {
        ast::Expr::IndexExpr(index) => Some(index),
        _ => None,
    }
}

fn copies(sema: &Sema<'_>, expr: ast::Expr, binding: Local<'_>) -> Option<bool> {
    let ast::Expr::BinExpr(assign) = extraction::ungroup(expr)? else {
        return Some(false);
    };
    if assign.op_kind()? != (ast::BinaryOp::Assignment { op: None }) {
        return Some(false);
    }
    let ast::Expr::IndexExpr(left) = extraction::ungroup(assign.lhs()?)? else {
        return Some(false);
    };
    let Some(right) = indexed_value(sema, assign.rhs()?) else {
        return Some(false);
    };
    let dst = left.base()?;
    let src = right.base()?;
    let distinct = extraction::local(sema, dst.clone()) != extraction::local(sema, src.clone());
    Some(
        distinct
            && is_slice_like(sema, &dst)?
            && is_slice_like(sema, &src)?
            && stable_base(sema, dst, binding)?
            && stable_base(sema, src, binding)?
            && advances(sema, left.index()?, binding)?
            && advances(sema, right.index()?, binding)?,
    )
}

pub(crate) fn of(sema: &Sema<'_>, source: &SourceFile, span: Span) -> Result<Answer, Reason> {
    let loop_ = node::<ast::ForExpr>(source, span).ok_or(Reason::NoNode)?;
    let ast::Pat::IdentPat(pat) = loop_.pat().ok_or(Reason::NoNode)? else {
        return Ok(Answer::Holds(false));
    };
    let binding = sema.to_def(&pat).ok_or(Reason::Unresolved)?;
    let statement_list = loop_
        .loop_body()
        .and_then(|body| body.stmt_list())
        .ok_or(Reason::NoNode)?;
    let mut found = false;
    for statement in statement_list.statements() {
        let ast::Stmt::ExprStmt(statement) = statement else {
            return Ok(Answer::Holds(false));
        };
        let expr = statement.expr().ok_or(Reason::NoNode)?;
        if copies(sema, expr, binding) != Some(true) {
            return Ok(Answer::Holds(false));
        }
        found = true;
    }
    if let Some(tail) = statement_list.tail_expr() {
        return Ok(Answer::Holds(copies(sema, tail, binding) == Some(true)));
    }
    Ok(Answer::Holds(found))
}
