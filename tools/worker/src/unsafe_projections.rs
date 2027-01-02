use ra_ap_hir::{ModuleDef, PathResolution, Semantics, Variant};
use ra_ap_ide_db::RootDatabase;
use ra_ap_syntax::{AstNode, TextRange, ast};
use whippy_evidence::Reason;

/// Finds the written base responsible for an unsafe raw field projection.
/// Safe projections return `Ok(None)`; unsupported evidence is an error.
pub fn base(
    sema: &Semantics<'_, RootDatabase>,
    expression: &ast::Expr,
) -> Result<Option<TextRange>, Reason> {
    let mut cursor = expression.clone();
    while let ast::Expr::FieldExpr(field) = cursor {
        let resolved = sema
            .resolve_field(&field)
            .and_then(|member| member.left())
            .ok_or(Reason::Unresolved)?;
        let receiver = field.expr().ok_or(Reason::NoNode)?;
        if !matches!(
            resolved.parent_def(sema.db),
            Variant::Struct(_) | Variant::Union(_)
        ) {
            return Err(Reason::Unresolved);
        }
        if sema
            .expr_adjustments(&receiver)
            .is_some_and(|steps| !steps.is_empty())
        {
            // The dereference reads the stored reference. An unadjusted final
            // field, even a reference-valued one, is only a place.
            return union_reference_projection(sema, &receiver);
        }
        cursor = crate::vector::unparen(receiver).ok_or(Reason::NoNode)?;
    }

    let base_range = cursor.syntax().text_range();
    match cursor {
        ast::Expr::PrefixExpr(prefix) if prefix.op_kind() == Some(ast::UnaryOp::Deref) => {
            let operand = prefix.expr().ok_or(Reason::NoNode)?;
            let ty = sema
                .type_of_expr(&operand)
                .ok_or(Reason::UnknownType)?
                .original;
            if ty.is_raw_ptr()
                && (matches!(operand, ast::Expr::PathExpr(_))
                    || raw_address_of_local(sema, &operand)?)
            {
                Ok(Some(base_range))
            } else {
                Err(Reason::Unresolved)
            }
        },
        ast::Expr::PathExpr(path) => {
            let resolution = sema.resolve_path(&path.path().ok_or(Reason::NoNode)?);
            match resolution {
                Some(PathResolution::Def(ModuleDef::Static(item))) if item.is_mut(sema.db) => {
                    Ok(Some(base_range))
                },
                Some(PathResolution::Local(_)) => Ok(None),
                _ => Err(Reason::Unresolved),
            }
        },
        _ => Err(Reason::Unresolved),
    }
}

fn union_reference_projection(
    sema: &Semantics<'_, RootDatabase>,
    expression: &ast::Expr,
) -> Result<Option<TextRange>, Reason> {
    let ast::Expr::FieldExpr(field) = expression else {
        return Err(Reason::Unresolved);
    };
    let resolved = sema
        .resolve_field(field)
        .and_then(|member| member.left())
        .ok_or(Reason::Unresolved)?;
    if !matches!(resolved.parent_def(sema.db), Variant::Union(_)) {
        return Err(Reason::Unresolved);
    }
    let info = sema.type_of_expr(expression).ok_or(Reason::UnknownType)?;
    if info.original.is_reference()
        && let Some(ast::Expr::PathExpr(base)) = field.expr()
        && matches!(
            sema.resolve_path(&base.path().ok_or(Reason::NoNode)?),
            Some(PathResolution::Local(_))
        )
    {
        Ok(Some(expression.syntax().text_range()))
    } else {
        Err(Reason::Unresolved)
    }
}

fn raw_address_of_local(
    sema: &Semantics<'_, RootDatabase>,
    expression: &ast::Expr,
) -> Result<bool, Reason> {
    let ast::Expr::RefExpr(reference) = expression else {
        return Ok(false);
    };
    if reference.raw_token().is_none() {
        return Ok(false);
    }
    let Some(ast::Expr::PathExpr(path)) = reference.expr() else {
        return Ok(false);
    };
    match sema.resolve_path(&path.path().ok_or(Reason::NoNode)?) {
        Some(PathResolution::Local(_)) => Ok(true),
        Some(_) => Ok(false),
        None => Err(Reason::Unresolved),
    }
}
