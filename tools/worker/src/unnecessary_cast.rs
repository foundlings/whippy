//! Prove the origin of a primitive value used in a same-type cast.
use crate::constant::initializer;
use ra_ap_hir::{ModuleDef, PathResolution, Semantics};
use ra_ap_ide_db::RootDatabase;
use ra_ap_syntax::{AstNode, SourceFile, ast};
use whippy_evidence::{Answer, Reason, Span};

type Sema<'db> = Semantics<'db, RootDatabase>;

fn written_builtin_type(sema: &Sema<'_>, ty: ast::Type) -> Result<bool, Reason> {
    let ast::Type::PathType(ty) = ty else {
        return Ok(false);
    };
    let path = ty.path().ok_or(Reason::NoNode)?;
    let resolution = sema.resolve_path(&path).ok_or(Reason::Unresolved)?;
    Ok(matches!(
        resolution,
        PathResolution::Def(ModuleDef::BuiltinType(_))
    ))
}

fn written_primitive_return(sema: &Sema<'_>, call: &ast::CallExpr) -> Result<bool, Reason> {
    let Some(ast::Expr::PathExpr(callee)) = call.expr() else {
        return Ok(false);
    };
    let path = callee.path().ok_or(Reason::NoNode)?;
    let resolution = sema.resolve_path(&path).ok_or(Reason::Unresolved)?;
    let PathResolution::Def(ModuleDef::Function(function)) = resolution else {
        return Ok(false);
    };
    let current = sema.scope(call.syntax()).ok_or(Reason::Unresolved)?.krate();
    if function.module(sema.db).krate(sema.db) != current {
        return Ok(false);
    }
    let declaration = sema.source(function).ok_or(Reason::Unresolved)?.value;
    let Some(ret) = declaration.ret_type().and_then(|ret| ret.ty()) else {
        return Ok(false);
    };
    let ast::Type::PathType(ret) = ret else {
        return Ok(false);
    };
    let path = ret.path().ok_or(Reason::NoNode)?;
    let resolution = sema.resolve_path(&path).ok_or(Reason::Unresolved)?;
    Ok(matches!(
        resolution,
        PathResolution::Def(ModuleDef::BuiltinType(_))
    ))
}

fn inherent_powi_cast(sema: &Sema<'_>, cast: &ast::CastExpr) -> Result<bool, Reason> {
    let operand = cast.expr().ok_or(Reason::NoNode)?;
    let Some(ast::Expr::MethodCallExpr(call)) = crate::vector::unparen(operand) else {
        return Ok(false);
    };
    if !call.name_ref().is_some_and(|name| name.text() == "powi") {
        return Ok(false);
    }
    let target = cast.ty().ok_or(Reason::NoNode)?;
    Ok(written_builtin_type(sema, target)?
        && crate::float_accuracy::primitive_precision(sema, &call)?.is_some())
}

pub(crate) fn source(sema: &Sema<'_>, source: &SourceFile, span: Span) -> Result<Answer, Reason> {
    let expression = crate::macro_operand::written_operand(sema, source, span, Some);
    if let Some(ast::Expr::CastExpr(cast)) = expression {
        let target = cast.ty().ok_or(Reason::NoNode)?;
        if !written_builtin_type(sema, target)? {
            return Ok(Answer::Holds(false));
        }
        return Ok(Answer::Holds(
            inherent_powi_cast(sema, &cast)?
                || crate::trait_result_cast::check(sema, &cast)?
                || removable(sema, &cast)?,
        ));
    }
    let Some(ast::Expr::PathExpr(path)) = expression else {
        return Ok(Answer::Holds(false));
    };
    let path = path.path().ok_or(Reason::NoNode)?;
    let resolution = sema.resolve_path(&path).ok_or(Reason::Unresolved)?;
    let PathResolution::Local(local) = resolution else {
        return Ok(Answer::Holds(false));
    };
    let binding = local.primary_source(sema.db);
    sema.parse_or_expand(binding.source.file_id);
    let Some(binding) = binding.as_ident_pat() else {
        return Ok(Answer::Holds(false));
    };
    let Some(statement) = binding.syntax().parent().and_then(ast::LetStmt::cast) else {
        return Ok(Answer::Holds(false));
    };
    if let Some(ty) = statement.ty() {
        return written_builtin_type(sema, ty).map(Answer::Holds);
    }
    let Some(ast::Expr::CallExpr(call)) = initializer(sema, local) else {
        return Ok(Answer::Holds(false));
    };
    written_primitive_return(sema, &call).map(Answer::Holds)
}

fn removable(sema: &Sema<'_>, cast: &ast::CastExpr) -> Result<bool, Reason> {
    let operand = cast.expr().ok_or(Reason::NoNode)?;
    let target = sema
        .type_of_expr(&ast::Expr::CastExpr(cast.clone()))
        .ok_or(Reason::Unresolved)?
        .original;
    let from = sema
        .type_of_expr(&operand)
        .ok_or(Reason::Unresolved)?
        .original;
    let expr = crate::vector::unparen(operand).ok_or(Reason::NoNode)?;
    if let ast::Expr::Literal(l) = &expr
        && matches!(l.kind(),ast::LiteralKind::IntNumber(ref n) if n.suffix().is_none())
    {
        return Ok(target.is_int_or_uint());
    }
    if let ast::Expr::PrefixExpr(prefix) = &expr
        && matches!(
            prefix.op_kind(),
            Some(ast::UnaryOp::Neg | ast::UnaryOp::Not)
        )
        && let Some(ast::Expr::Literal(l)) = prefix.expr().and_then(crate::vector::unparen)
        && matches!(l.kind(),ast::LiteralKind::IntNumber(ref n) if n.suffix().is_none())
    {
        return Ok(target.is_int_or_uint());
    }
    if from != target || from.as_builtin().is_none() {
        return Ok(false);
    }
    #[expect(
        clippy::wildcard_enum_match_arm,
        reason = "Unsupported expressions provide no cast proof"
    )]
    match expr {
        ast::Expr::Literal(_) => Ok(true),
        ast::Expr::PrefixExpr(prefix) => Ok(prefix.op_kind() != Some(ast::UnaryOp::Deref)
            || prefix
                .expr()
                .and_then(|e| sema.type_of_expr(&e))
                .is_some_and(|t| t.original.is_reference())),
        ast::Expr::BinExpr(binary) => Ok(binary
            .lhs()
            .and_then(|e| sema.type_of_expr(&e))
            .is_some_and(|t| t.original.as_adt().is_some())),
        ast::Expr::PathExpr(p) => {
            let Some(PathResolution::Local(local)) =
                p.path().and_then(|path| sema.resolve_path(&path))
            else {
                return Ok(false);
            };
            Ok(
                matches!(initializer(sema,local),Some(ast::Expr::Literal(l)) if matches!(l.kind(),ast::LiteralKind::IntNumber(n) if n.suffix().is_some())),
            )
        },
        _ => Ok(false),
    }
}
