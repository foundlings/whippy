//! Prove that a bounded loop copies contiguous elements of standard collections.
use crate::{
    answer::node,
    extraction::{self, Sema},
};
use std::collections::HashSet;
use ra_ap_hir::{Local, ModuleDef, PathResolution};
use ra_ap_syntax::{
    AstNode, SourceFile, ast,
    ast::{HasArgList, HasLoopBody},
};
use whippy_evidence::{Answer, Reason, Span};

fn offset(sema: &Sema<'_>, expr: ast::Expr, moving: &HashSet<Local<'_>>) -> Option<bool> {
    let expr = extraction::ungroup(expr)?;
    if let ast::Expr::Literal(literal) = expr {
        return Some(matches!(literal.kind(), ast::LiteralKind::IntNumber(_)));
    }
    let ast::Expr::PathExpr(path) = expr else {
        return Some(false);
    };
    match sema.resolve_path(&path.path()?)? {
        PathResolution::Local(local) => Some(!moving.contains(&local)),
        PathResolution::Def(ModuleDef::Const(_)) => Some(true),
        PathResolution::Def(_)
        | PathResolution::TypeParam(_)
        | PathResolution::ConstParam(_)
        | PathResolution::SelfType(_)
        | PathResolution::BuiltinAttr(_)
        | PathResolution::ToolModule(_)
        | PathResolution::DeriveHelper(_) => Some(false),
    }
}

fn index_binding<'db>(
    sema: &Sema<'db>,
    expr: ast::Expr,
    moving: &HashSet<Local<'db>>,
) -> Option<Local<'db>> {
    let expr = extraction::ungroup(expr)?;
    let ast::Expr::BinExpr(binary) = expr else {
        return extraction::local(sema, expr).filter(|local| moving.contains(local));
    };
    let lhs = binary.lhs()?;
    let rhs = binary.rhs()?;
    let operation = binary.op_kind()?;
    let left = extraction::local(sema, lhs.clone()).filter(|local| moving.contains(local));
    if matches!(
        operation,
        ast::BinaryOp::ArithOp(ast::ArithOp::Add | ast::ArithOp::Sub)
    ) && let Some(left) = left
    {
        return offset(sema, rhs, moving)?.then_some(left);
    }
    if operation != ast::BinaryOp::ArithOp(ast::ArithOp::Add) {
        return None;
    }
    let right = extraction::local(sema, rhs).filter(|local| moving.contains(local))?;
    offset(sema, lhs, moving)?.then_some(right)
}

fn stable_base(sema: &Sema<'_>, expr: ast::Expr, moving: &HashSet<Local<'_>>) -> Option<bool> {
    let expr = extraction::ungroup(expr)?;
    #[expect(
        clippy::wildcard_enum_match_arm,
        reason = "Unknown bases cannot be assumed stable across iterations"
    )]
    match expr {
        ast::Expr::PathExpr(path) => {
            let path = path.path()?;
            match sema.resolve_path(&path)? {
                PathResolution::Local(local) => Some(!moving.contains(&local)),
                PathResolution::Def(ModuleDef::Const(_) | ModuleDef::Static(_)) => Some(true),
                PathResolution::Def(_)
                | PathResolution::TypeParam(_)
                | PathResolution::ConstParam(_)
                | PathResolution::SelfType(_)
                | PathResolution::BuiltinAttr(_)
                | PathResolution::ToolModule(_)
                | PathResolution::DeriveHelper(_) => Some(false),
            }
        },
        ast::Expr::IndexExpr(index) => {
            Some(stable_base(sema, index.base()?, moving)? && offset(sema, index.index()?, moving)?)
        },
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
        #[expect(
            clippy::wildcard_enum_match_arm,
            reason = "Only recognized clone receivers prove a copy source"
        )]
        return match extraction::ungroup(call.receiver()?)? {
            ast::Expr::IndexExpr(index) => Some(index),
            _ => None,
        };
    }
    #[expect(
        clippy::wildcard_enum_match_arm,
        reason = "Other expression shapes cannot prove a slice copy"
    )]
    match expr {
        ast::Expr::IndexExpr(index) => Some(index),
        _ => None,
    }
}

fn copied_indexes<'db>(
    sema: &Sema<'db>,
    expr: ast::Expr,
    moving: &HashSet<Local<'db>>,
) -> Option<[Local<'db>; 2]> {
    let ast::Expr::BinExpr(assign) = extraction::ungroup(expr)? else {
        return None;
    };
    if assign.op_kind()? != (ast::BinaryOp::Assignment { op: None }) {
        return None;
    }
    let ast::Expr::IndexExpr(left) = extraction::ungroup(assign.lhs()?)? else {
        return None;
    };
    let right = indexed_value(sema, assign.rhs()?)?;
    let dst = left.base()?;
    let src = right.base()?;
    let distinct = extraction::local(sema, dst.clone()) != extraction::local(sema, src.clone());
    if !distinct
        || !is_slice_like(sema, &dst)?
        || !is_slice_like(sema, &src)?
        || !stable_base(sema, dst, moving)?
        || !stable_base(sema, src, moving)?
    {
        return None;
    }
    Some([
        index_binding(sema, left.index()?, moving)?,
        index_binding(sema, right.index()?, moving)?,
    ])
}

fn incremented_local<'db>(sema: &Sema<'db>, expr: ast::Expr) -> Option<Local<'db>> {
    let ast::Expr::BinExpr(assign) = extraction::ungroup(expr)? else {
        return None;
    };
    if assign.op_kind()?
        != (ast::BinaryOp::Assignment {
            op: Some(ast::ArithOp::Add),
        })
    {
        return None;
    }
    let ast::Expr::Literal(increment) = extraction::ungroup(assign.rhs()?)? else {
        return None;
    };
    let ast::LiteralKind::IntNumber(value) = increment.kind() else {
        return None;
    };
    if !value.value().is_ok_and(|increment| increment == 1) {
        return None;
    }
    let local = extraction::local(sema, assign.lhs()?)?;
    local.ty(sema.db).is_int_or_uint().then_some(local)
}

fn initialized_before(sema: &Sema<'_>, loop_: &ast::ForExpr, counter: Local<'_>) -> Option<bool> {
    let source = counter.primary_source(sema.db);
    let binding = source.as_ident_pat()?;
    let declaration = binding.syntax().parent().and_then(ast::LetStmt::cast)?;
    declaration.initializer()?;
    let owner = loop_.syntax().ancestors().find_map(ast::StmtList::cast)?;
    if declaration.syntax().parent().as_ref() != Some(owner.syntax()) {
        return Some(false);
    }
    let start = declaration.syntax().text_range().end();
    let stop = loop_.syntax().text_range().start();
    Some(
        start <= stop
            && !owner
                .statements()
                .filter(|statement| {
                    let range = statement.syntax().text_range();
                    start <= range.start() && range.end() <= stop
                })
                .flat_map(|statement| statement.syntax().descendants())
                .filter_map(ast::PathExpr::cast)
                .any(|path| extraction::local(sema, path.into()) == Some(counter)),
    )
}

fn copies_contiguously(sema: &Sema<'_>, loop_: &ast::ForExpr) -> Option<bool> {
    let ast::Pat::IdentPat(pat) = loop_.pat()? else {
        return Some(false);
    };
    let binding = sema.to_def(&pat)?;
    let statements = loop_.loop_body()?.stmt_list()?;
    let mut expressions: Vec<_> = statements
        .statements()
        .map(|stmt| {
            let ast::Stmt::ExprStmt(stmt) = stmt else {
                return None;
            };
            stmt.expr()
        })
        .collect::<Option<_>>()?;
    expressions.extend(statements.tail_expr());
    let mut moving = HashSet::from([binding]);
    while let Some(counter) = expressions
        .last()
        .and_then(|expr| incremented_local(sema, expr.clone()))
    {
        if !moving.insert(counter) || !initialized_before(sema, loop_, counter)? {
            return Some(false);
        }
        expressions.pop();
    }
    if expressions.is_empty() {
        return Some(false);
    }
    let mut used = HashSet::from([binding]);
    for expr in expressions {
        used.extend(copied_indexes(sema, expr, &moving)?);
    }
    Some(used == moving)
}

pub(crate) fn of(sema: &Sema<'_>, source: &SourceFile, span: Span) -> Result<Answer, Reason> {
    let loop_ = node::<ast::ForExpr>(source, span).ok_or(Reason::NoNode)?;
    Ok(Answer::Holds(
        copies_contiguously(sema, &loop_) == Some(true),
    ))
}
