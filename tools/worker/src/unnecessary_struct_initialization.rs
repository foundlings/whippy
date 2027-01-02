//! Prove local identity, type equality and borrow safety for unchanged records.
use ra_ap_hir::{Adt, ModuleDef, PathResolution};
use ra_ap_syntax::{AstNode, SourceFile, ast, ast::RangeItem};
use whippy_evidence::{Answer, Reason, Span};

use crate::{definition, extraction::Sema};

fn local_source<'db>(
    sema: &Sema<'db>,
    expr: &ast::Expr,
) -> Result<Option<ra_ap_hir::Local<'db>>, Reason> {
    let ast::Expr::PathExpr(path) = expr else {
        return Ok(None);
    };
    match sema
        .resolve_path(&path.path().ok_or(Reason::NoNode)?)
        .ok_or(Reason::Unresolved)?
    {
        PathResolution::Local(local) => Ok(Some(local)),
        _ => Ok(None),
    }
}

fn standard_type(sema: &Sema<'_>, ty: &ra_ap_hir::Type<'_>, path: &str) -> bool {
    ty.as_adt().is_some_and(|adt| {
        definition::builtin_path(sema.db, ModuleDef::Adt(adt)).as_deref() == Some(path)
    })
}

fn range_source(sema: &Sema<'_>, expression: &ast::RangeExpr) -> Result<Answer, Reason> {
    if expression.op_kind() != Some(ast::RangeOp::Exclusive) {
        return Ok(Answer::Holds(false));
    }
    let start = expression.start().ok_or(Reason::NoNode)?;
    let end = expression.end().ok_or(Reason::NoNode)?;
    let ast::Expr::FieldExpr(start_field) = start else {
        return Ok(Answer::Holds(false));
    };
    let ast::Expr::FieldExpr(end_field) = end else {
        return Ok(Answer::Holds(false));
    };
    if !start_field
        .name_ref()
        .is_some_and(|name| name.text() == "start")
        || !end_field
            .name_ref()
            .is_some_and(|name| name.text() == "end")
    {
        return Ok(Answer::Holds(false));
    }
    let start_source = start_field.expr().ok_or(Reason::NoNode)?;
    let end_source = end_field.expr().ok_or(Reason::NoNode)?;
    let Some(first) = local_source(sema, &start_source)? else {
        return Ok(Answer::Holds(false));
    };
    if local_source(sema, &end_source)? != Some(first) {
        return Ok(Answer::Holds(false));
    }
    let source_type = sema
        .type_of_expr(&start_source)
        .ok_or(Reason::UnknownType)?
        .original;
    if !standard_type(sema, &source_type, "ops::range::Range") {
        return Ok(Answer::Holds(false));
    }
    let ty = sema
        .type_of_expr(&ast::Expr::RangeExpr(expression.clone()))
        .ok_or(Reason::UnknownType)?
        .original;
    Ok(Answer::Holds(
        ty == source_type
            && !ty.contains_unknown()
            && borrow_safe(
                expression.syntax(),
                ty.is_copy(sema.db),
                first.is_mut(sema.db),
            ),
    ))
}

fn boxed_temporary(
    sema: &Sema<'_>,
    expression: &ast::Expr,
    ty: &ra_ap_hir::Type<'_>,
) -> Result<bool, Reason> {
    let ast::Expr::PrefixExpr(deref) = expression else {
        return Ok(false);
    };
    if deref.op_kind() != Some(ast::UnaryOp::Deref) {
        return Ok(false);
    }
    let value = deref.expr().ok_or(Reason::NoNode)?;
    let ast::Expr::CallExpr(call) = &value else {
        return Ok(false);
    };
    let Some(whippy_evidence::Definition::Method {
        owner:
            whippy_evidence::Owner::Inherent {
                origin: whippy_evidence::Origin::Builtin,
                path,
            },
        name,
    }) = definition::call(sema, call)
    else {
        return Ok(false);
    };
    if path != "boxed::Box" || name != "new" {
        return Ok(false);
    }
    let box_type = sema
        .type_of_expr(&value)
        .ok_or(Reason::UnknownType)?
        .original;
    if !standard_type(sema, &box_type, "boxed::Box") {
        return Ok(false);
    }
    let result_type = sema
        .type_of_expr(expression)
        .ok_or(Reason::UnknownType)?
        .original;
    Ok(&result_type == ty)
}

pub fn same_type(sema: &Sema<'_>, source: &SourceFile, span: Span) -> Result<Answer, Reason> {
    let expression = crate::answer::node::<ast::Expr>(source, span).ok_or(Reason::NoNode)?;
    if let ast::Expr::RangeExpr(range) = &expression {
        return range_source(sema, range);
    }
    let ast::Expr::RecordExpr(record) = expression else {
        return Ok(Answer::Holds(false));
    };
    let ty = sema
        .type_of_expr(&ast::Expr::RecordExpr(record.clone()))
        .ok_or(Reason::UnknownType)?
        .original;
    let Some(Adt::Struct(def)) = ty.as_adt() else {
        return Ok(Answer::Holds(false));
    };
    if def.fields(sema.db).is_empty()
        || ty.contains_unknown()
        || !sema.record_literal_missing_fields(&record).is_empty()
    {
        return Ok(Answer::Holds(false));
    }
    let fields = record.record_expr_field_list().ok_or(Reason::NoNode)?;
    let spread = fields.spread();
    let mut local = None;
    for field in fields.fields() {
        let ast::Expr::FieldExpr(projection) = field.expr().ok_or(Reason::NoNode)? else {
            return Ok(Answer::Holds(false));
        };
        if projection.name_ref().ok_or(Reason::NoNode)?.text()
            != field.name_ref().ok_or(Reason::NoNode)?.text()
        {
            return Ok(Answer::Holds(false));
        }
        let source = projection.expr().ok_or(Reason::NoNode)?;
        if sema
            .type_of_expr(&source)
            .ok_or(Reason::UnknownType)?
            .original
            != ty
        {
            return Ok(Answer::Holds(false));
        }
        let Some(found) = local_source(sema, &source)? else {
            return Ok(Answer::Holds(false));
        };
        if local.is_some_and(|first| first != found) {
            return Ok(Answer::Holds(false));
        }
        local = Some(found);
    }
    if let Some(base) = spread {
        if boxed_temporary(sema, &base, &ty)? {
            return Ok(Answer::Holds(true));
        }
        if let ast::Expr::PrefixExpr(deref) = &base
            && deref.op_kind() == Some(ast::UnaryOp::Deref)
            && let Some(ast::Expr::PathExpr(path)) = deref.expr()
            && path
                .path()
                .is_some_and(|written| written.to_string() == "self")
        {
            let base_ty = sema
                .type_of_expr(&base)
                .ok_or(Reason::UnknownType)?
                .original;
            let receiver = sema
                .type_of_expr(&ast::Expr::PathExpr(path))
                .ok_or(Reason::UnknownType)?
                .original;
            return Ok(Answer::Holds(
                base_ty == ty
                    && base_ty.is_copy(sema.db)
                    && receiver
                        .as_reference()
                        .is_some_and(|(target, _)| target == ty),
            ));
        }
        if sema
            .type_of_expr(&base)
            .ok_or(Reason::UnknownType)?
            .original
            != ty
        {
            return Ok(Answer::Holds(false));
        }
        let Some(found) = local_source(sema, &base)? else {
            return Ok(Answer::Holds(false));
        };
        if local.is_some_and(|first| first != found) {
            return Ok(Answer::Holds(false));
        }
        local = Some(found);
    }
    let Some(local) = local else {
        return Ok(Answer::Holds(false));
    };
    Ok(Answer::Holds(borrow_safe(
        record.syntax(),
        ty.is_copy(sema.db),
        local.is_mut(sema.db),
    )))
}

fn borrow_safe(node: &ra_ap_syntax::SyntaxNode, copy: bool, mutable: bool) -> bool {
    let parent = node
        .ancestors()
        .skip(1)
        .find(|node| !ast::ParenExpr::can_cast(node.kind()));
    match parent.and_then(ast::RefExpr::cast) {
        Some(borrow) => !copy && (borrow.mut_token().is_none() || mutable),
        None => true,
    }
}
