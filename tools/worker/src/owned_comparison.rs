use ra_ap_hir::{LangItem, Semantics, Trait};
use ra_ap_ide_db::RootDatabase;
use ra_ap_syntax::{SourceFile, ast};
use whippy_evidence::{Answer, Reason, Span};

pub fn of(
    sema: &Semantics<'_, RootDatabase>,
    source: &SourceFile,
    conversion_span: Span,
    other_span: Span,
) -> Result<Answer, Reason> {
    let call = crate::answer::node::<ast::MethodCallExpr>(source, conversion_span)
        .ok_or(Reason::NoNode)?;
    let receiver = call.receiver().ok_or(Reason::NoNode)?;
    let other = crate::answer::node::<ast::Expr>(source, other_span).ok_or(Reason::NoNode)?;
    let receiver_type = sema
        .type_of_expr(&receiver)
        .ok_or(Reason::UnknownType)?
        .original;
    let other_type = sema
        .type_of_expr(&other)
        .ok_or(Reason::UnknownType)?
        .original;
    let owner_type = sema
        .type_of_expr(&ast::Expr::MethodCallExpr(call))
        .ok_or(Reason::UnknownType)?
        .original;
    if receiver_type.contains_unknown()
        || other_type.contains_unknown()
        || owner_type.contains_unknown()
    {
        return Err(Reason::UnknownType);
    }
    let owner = owner_type
        .strip_references()
        .as_adt()
        .or_else(|| receiver_type.strip_references().as_adt())
        .or_else(|| other_type.strip_references().as_adt())
        .ok_or(Reason::NoNode)?;
    let equality = Trait::lang(
        sema.db,
        owner.module(sema.db).krate(sema.db),
        LangItem::PartialEq,
    )
    .ok_or(Reason::Unresolved)?;
    let receiver_base = receiver_type.strip_references();
    let other_base = other_type.strip_references();
    let applies = receiver_type.impls_trait(sema.db, equality, std::slice::from_ref(&other_type))
        || receiver_type.impls_trait(sema.db, equality, std::slice::from_ref(&other_base))
        || receiver_base.impls_trait(sema.db, equality, std::slice::from_ref(&other_type))
        || receiver_base.impls_trait(sema.db, equality, std::slice::from_ref(&other_base))
        || other_type.impls_trait(sema.db, equality, std::slice::from_ref(&receiver_type))
        || other_type.impls_trait(sema.db, equality, std::slice::from_ref(&receiver_base))
        || other_base.impls_trait(sema.db, equality, std::slice::from_ref(&receiver_type))
        || other_base.impls_trait(sema.db, equality, std::slice::from_ref(&receiver_base));
    Ok(Answer::Holds(applies))
}
