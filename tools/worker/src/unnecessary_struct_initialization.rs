//! Prove local identity, type equality and borrow safety for an unchanged record.
use ra_ap_hir::{Adt, PathResolution};
use ra_ap_syntax::{AstNode, SourceFile, ast};
use whippy_evidence::{Answer, Reason, Span};
use crate::extraction::Sema;

pub fn same_type(sema: &Sema<'_>, source: &SourceFile, span: Span) -> Result<Answer, Reason> {
    let record = crate::answer::node::<ast::RecordExpr>(source, span).ok_or(Reason::NoNode)?;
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
    let mut local = None;
    for expr in fields
        .spread()
        .into_iter()
        .chain(fields.fields().filter_map(|field| match field.expr()? {
            ast::Expr::FieldExpr(projection) => projection.expr(),
            _ => None,
        }))
    {
        let ast::Expr::PathExpr(path) = &expr else {
            return Ok(Answer::Holds(false));
        };
        let Some(PathResolution::Local(found)) =
            sema.resolve_path(&path.path().ok_or(Reason::NoNode)?)
        else {
            return Ok(Answer::Holds(false));
        };
        if local.is_some_and(|first| first != found)
            || sema
                .type_of_expr(&expr)
                .ok_or(Reason::UnknownType)?
                .original
                != ty
        {
            return Ok(Answer::Holds(false));
        }
        local = Some(found);
    }
    let binding = local.ok_or(Reason::Unresolved)?;
    let parent = record
        .syntax()
        .ancestors()
        .skip(1)
        .find(|n| !ast::ParenExpr::can_cast(n.kind()));
    if let Some(borrow) = parent.and_then(ast::RefExpr::cast)
        && (ty.is_copy(sema.db) || (borrow.mut_token().is_some() && !binding.is_mut(sema.db)))
    {
        return Ok(Answer::Holds(false));
    }
    Ok(Answer::Holds(true))
}
