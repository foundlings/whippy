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
    if let_expr.syntax().ancestors().find_map(|node| {
        if let Some(function) = ast::Fn::cast(node.clone()) {
            return Some(function.const_token().is_some());
        }
        (ast::Const::can_cast(node.kind())
            || ast::Static::can_cast(node.kind())
            || ast::BlockExpr::cast(node).is_some_and(|b| b.const_token().is_some()))
        .then_some(true)
    }) == Some(true)
    {
        return Ok(Answer::Holds(false));
    }
    let has_reference_adjustment = pattern
        .syntax()
        .descendants()
        .filter_map(ast::Pat::cast)
        .any(|nested| {
            sema.pattern_adjustments(&nested)
                .first()
                .is_some_and(ra_ap_hir::Type::is_reference)
        });
    if has_reference_adjustment {
        return Ok(Answer::Holds(false));
    }
    let initializer_type = sema
        .type_of_expr(&initializer)
        .ok_or(Reason::UnknownType)?
        .original;
    let pattern_type = sema
        .type_of_pat(&pattern)
        .ok_or(Reason::UnknownType)?
        .original;
    if initializer_type.contains_unknown() || pattern_type.contains_unknown() {
        return Err(Reason::UnknownType);
    }
    let scope = sema.scope(let_expr.syntax()).ok_or(Reason::Unresolved)?;
    let equality =
        Trait::lang(sema.db, scope.krate(), LangItem::PartialEq).ok_or(Reason::Unresolved)?;
    Ok(Answer::Holds(initializer_type.impls_trait(
        sema.db,
        equality,
        std::slice::from_ref(&pattern_type),
    )))
}
