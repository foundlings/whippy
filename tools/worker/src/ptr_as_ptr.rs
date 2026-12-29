//! Prove pointer mutability and a sized destination.
use ra_ap_hir::{LangItem, Semantics, Trait};
use ra_ap_ide_db::RootDatabase;
use ra_ap_syntax::{AstNode, SyntaxNode, ast};
use whippy_evidence::Reason;

pub fn check(sema: &Semantics<'_, RootDatabase>, cast: ast::CastExpr) -> Result<bool, Reason> {
    let operand = cast.expr().ok_or(Reason::NoNode)?;
    let written_target = cast.ty().ok_or(Reason::NoNode)?;
    let input = sema
        .type_of_expr(&operand)
        .ok_or(Reason::UnknownType)?
        .original;
    let output = sema
        .type_of_expr(&ast::Expr::CastExpr(cast))
        .ok_or(Reason::UnknownType)?
        .original;
    if output.contains_unknown() {
        return Err(Reason::UnknownType);
    }
    let Some((target, to_mutability)) = output.as_raw_ptr() else {
        return Ok(false);
    };
    let from_mutability = if input.contains_unknown() {
        crate::pointers::inferred_null_mutability(sema, operand.clone())
            .ok_or(Reason::UnknownType)?
    } else if let Some((_, mutability)) = input.as_raw_ptr() {
        mutability
    } else {
        return Ok(false);
    };
    if from_mutability != to_mutability {
        return Ok(false);
    }
    require_resolved_source(sema, operand.clone())?;
    require_resolved_types(sema, written_target.syntax())?;
    let scope = sema.scope(operand.syntax()).ok_or(Reason::Unresolved)?;
    let sized = Trait::lang(sema.db, scope.krate(), LangItem::Sized).ok_or(Reason::Unresolved)?;
    Ok(target.impls_trait(sema.db, sized, &[]))
}

fn require_resolved_source(
    sema: &Semantics<'_, RootDatabase>,
    operand: ast::Expr,
) -> Result<(), Reason> {
    let expression = crate::pointers::ungroup(operand).ok_or(Reason::NoNode)?;
    // Inference can recover these unresolved expressions as the cast's target type.
    #[expect(
        clippy::wildcard_enum_match_arm,
        reason = "only direct references and call sites require an additional resolution check"
    )]
    match &expression {
        ast::Expr::PathExpr(path) => {
            sema.resolve_path(&path.path().ok_or(Reason::NoNode)?)
                .ok_or(Reason::Unresolved)?;
        },
        ast::Expr::CallExpr(call) => {
            sema.resolve_expr_as_callable(&call.expr().ok_or(Reason::NoNode)?)
                .ok_or(Reason::Unresolved)?;
        },
        ast::Expr::MethodCallExpr(call) => {
            sema.resolve_method_call(call).ok_or(Reason::Unresolved)?;
        },
        _ => {},
    }
    require_resolved_types(sema, expression.syntax())
}

fn require_resolved_types(
    sema: &Semantics<'_, RootDatabase>,
    syntax: &SyntaxNode,
) -> Result<(), Reason> {
    for part in syntax.descendants().filter_map(ast::PathType::cast) {
        sema.resolve_path(&part.path().ok_or(Reason::NoNode)?)
            .ok_or(Reason::Unresolved)?;
    }
    Ok(())
}
