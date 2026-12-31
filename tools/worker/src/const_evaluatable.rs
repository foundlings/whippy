//! Narrow const-argument evidence for `chunks_exact_to_as_chunks`.
use crate::{answer::node, constant, standard_item};
use ra_ap_hir::{HirFileId, ModuleDef, PathResolution, Semantics};
use ra_ap_ide_db::RootDatabase;
use ra_ap_syntax::{AstNode, SourceFile, ast, ast::HasArgList};
use whippy_evidence::{Answer, Reason, Span, StandardItem};

type Sema<'db> = Semantics<'db, RootDatabase>;

pub fn of(sema: &Sema<'_>, source: &SourceFile, span: Span) -> Result<Answer, Reason> {
    let expression = node::<ast::Expr>(source, span).ok_or(Reason::NoNode)?;
    evaluatable(sema, source, span, &expression).map(Answer::Holds)
}

fn evaluatable(
    sema: &Sema<'_>,
    source: &SourceFile,
    span: Span,
    expression: &ast::Expr,
) -> Result<bool, Reason> {
    match expression {
        ast::Expr::PathExpr(path) => {
            let path = path.path().ok_or(Reason::NoNode)?;
            Ok(matches!(
                sema.resolve_path(&path),
                Some(PathResolution::ConstParam(_))
            ))
        },
        ast::Expr::BlockExpr(block)
            if block.const_token().is_some() || block.unsafe_token().is_some() =>
        {
            let Some(tail) = block.tail_expr() else {
                return Ok(false);
            };
            Ok(block.statements().next().is_none()
                && matches!(tail, ast::Expr::Literal(_))
                && matches!(constant::direct(sema, &tail)?, whippy_evidence::Constant::Integer(n) if n > 0))
        },
        ast::Expr::BlockExpr(block) => {
            if !block
                .statements()
                .all(|stmt| matches!(stmt, ast::Stmt::Item(ast::Item::Fn(_))))
            {
                return Ok(false);
            }
            let Some(ast::Expr::CallExpr(call)) = block.tail_expr() else {
                return Ok(false);
            };
            local_const_identity(sema, &call)
        },
        ast::Expr::CallExpr(call) => {
            if standard_size_of(sema, source, span, call)? {
                return Ok(true);
            }
            local_const_identity(sema, call)
        },
        _ => Ok(false),
    }
}

fn standard_size_of(
    sema: &Sema<'_>,
    source: &SourceFile,
    span: Span,
    call: &ast::CallExpr,
) -> Result<bool, Reason> {
    let Answer::Holds(true) = standard_item::of(sema, source, span, StandardItem::SizeOf)? else {
        return Ok(false);
    };
    let Some(ty) = call.syntax().descendants().find_map(ast::Type::cast) else {
        return Ok(false);
    };
    let resolved = sema.resolve_type(&ty).ok_or(Reason::UnknownType)?;
    let written_parameter = ty.syntax().descendants().any(|node| {
        let path = ast::PathType::cast(node.clone())
            .and_then(|path| path.path())
            .or_else(|| ast::PathExpr::cast(node).and_then(|path| path.path()));
        path.and_then(|path| sema.resolve_path(&path))
            .is_some_and(|resolution| {
                matches!(
                    resolution,
                    PathResolution::ConstParam(_) | PathResolution::TypeParam(_)
                )
            })
    });
    Ok(!written_parameter
        && !resolved.contains_unknown()
        && resolved.generic_params(sema.db).is_empty())
}

fn local_const_identity(sema: &Sema<'_>, call: &ast::CallExpr) -> Result<bool, Reason> {
    let Some(ast::Expr::PathExpr(callee)) = call.expr() else {
        return Ok(false);
    };
    let Some(PathResolution::Def(ModuleDef::Function(function))) =
        callee.path().and_then(|path| sema.resolve_path(&path))
    else {
        return Ok(false);
    };
    if !function.is_const(sema.db)
        || call
            .arg_list()
            .is_none_or(|args| args.args().next().is_some())
    {
        return Ok(false);
    }
    let mut arguments = call
        .syntax()
        .descendants()
        .filter_map(ast::ConstArg::cast)
        .filter_map(|argument| argument.expr());
    let Some(first) = arguments.next() else {
        return Ok(false);
    };
    if arguments.next().is_some() {
        return Ok(false);
    }
    {
        let argument = first;
        if !matches!(&argument, ast::Expr::Literal(_))
            || !matches!(constant::direct(sema, &argument)?, whippy_evidence::Constant::Integer(n) if n > 0)
        {
            return Ok(false);
        }
    }
    let source = sema.source(function).ok_or(Reason::NoNode)?;
    if !matches!(source.file_id, HirFileId::FileId(_)) {
        return Ok(false);
    }
    let body = source.value.body().ok_or(Reason::NoNode)?;
    if body.statements().next().is_some() {
        return Ok(false);
    }
    let Some(ast::Expr::PathExpr(result)) = body.tail_expr() else {
        return Ok(false);
    };
    let Some(path) = result.path() else {
        return Err(Reason::NoNode);
    };
    Ok(matches!(
        sema.resolve_path(&path),
        Some(PathResolution::ConstParam(_))
    ))
}
