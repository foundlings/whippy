use ra_ap_hir::{LangItem, Trait};
use ra_ap_syntax::{AstNode, SourceFile, ast};
use whippy_evidence::{Answer, Reason, Span};

pub fn of(
    sema: &crate::extraction::Sema<'_>,
    source: &SourceFile,
    span: Span,
) -> Result<Answer, Reason> {
    let let_expr = crate::answer::node::<ast::LetExpr>(source, span).ok_or(Reason::NoNode)?;
    let initializer = let_expr.expr().ok_or(Reason::NoNode)?;
    let pattern = let_expr.pat().ok_or(Reason::NoNode)?;
    if !unary(&pattern) {
        return Err(Reason::Unresolved);
    }
    if let_expr
        .syntax()
        .ancestors()
        .any(|ancestor| ast::Const::can_cast(ancestor.kind()) || ast::Static::can_cast(ancestor.kind()))
    {
        return Err(Reason::Unresolved);
    }
    let has_reference_adjustment = pattern
        .syntax()
        .descendants()
        .filter_map(ast::Pat::cast)
        .any(|nested| sema.pattern_adjustments(&nested).first().is_some_and(ra_ap_hir::Type::is_reference));
    if has_reference_adjustment {
        return Ok(Answer::Holds(false));
    }
    let initializer_type = sema.type_of_expr(&initializer).ok_or(Reason::UnknownType)?.original;
    let pattern_type = sema.type_of_pat(&pattern).ok_or(Reason::UnknownType)?.original;
    if initializer_type.contains_unknown() || pattern_type.contains_unknown() {
        return Err(Reason::UnknownType);
    }
    let scope = sema.scope(let_expr.syntax()).ok_or(Reason::Unresolved)?;
    let equality = Trait::lang(sema.db, scope.krate(), LangItem::PartialEq).ok_or(Reason::Unresolved)?;
    Ok(Answer::Holds(initializer_type.impls_trait(
        sema.db,
        equality,
        std::slice::from_ref(&pattern_type),
    )))
}

fn unary(pattern: &ast::Pat) -> bool {
    match pattern {
        ast::Pat::LiteralPat(_) | ast::Pat::PathPat(_) => true,
        ast::Pat::RefPat(value) => value.pat().is_some_and(|nested| unary(&nested)),
        ast::Pat::TuplePat(value) => value.args().all(|nested| unary(&nested)),
        ast::Pat::TupleStructPat(value) => value.args().all(|nested| unary(&nested)),
        ast::Pat::RecordPat(value) => value.record_pat_field_list().is_some_and(|fields| {
            fields.rest_pat().is_none()
                && fields
                    .fields()
                    .all(|field| field.pat().is_none_or(|nested| unary(&nested)))
        }),
        _ => false,
    }
}
