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

pub fn borrowed(
    sema: &Semantics<'_, RootDatabase>,
    source: &SourceFile,
    conversion_span: Span,
    other_span: Span,
) -> Result<Answer, Reason> {
    use ra_ap_syntax::ast::HasArgList;
    use whippy_evidence::{ComparisonEdit, StandardItem};
    let conversion =
        crate::answer::node::<ast::Expr>(source, conversion_span).ok_or(Reason::NoNode)?;
    let other = crate::answer::node::<ast::Expr>(source, other_span).ok_or(Reason::NoNode)?;
    let (argument, standard) = match &conversion {
        ast::Expr::CallExpr(call) => (
            call.arg_list()
                .and_then(|list| list.args().next())
                .ok_or(Reason::NoNode)?,
            StandardItem::StringFrom,
        ),
        ast::Expr::MethodCallExpr(call) => (
            call.receiver().ok_or(Reason::NoNode)?,
            StandardItem::ToOwned,
        ),
        _ => return Ok(Answer::BorrowedComparison(None)),
    };
    if !matches!(
        crate::standard_item::of(sema, source, conversion_span, standard)?,
        Answer::Holds(true)
    ) {
        return Ok(Answer::BorrowedComparison(None));
    }
    let ty = |expr: &ast::Expr| {
        sema.type_of_expr(expr)
            .map(|t| t.original)
            .filter(|t| !t.contains_unknown())
            .ok_or(Reason::UnknownType)
    };
    let arg = ty(&argument)?;
    let Some((referent, _)) = arg.as_reference() else {
        return Ok(Answer::BorrowedComparison(None));
    };
    let other = ty(&other)?;
    let result = ty(&conversion)?;
    let edit = if standard == StandardItem::ToOwned {
        (referent.is_char() && result.is_char() && other.is_char())
            .then_some(ComparisonEdit::Dereference)
    } else if referent.is_str() {
        let builtin = |t: &ra_ap_hir::Type<'_>| {
            t.as_adt().and_then(|adt| {
                crate::definition::builtin_path(sema.db, ra_ap_hir::ModuleDef::Adt(adt))
            })
        };
        match builtin(&result).as_deref() {
            Some("string::String")
                if other
                    .as_reference()
                    .is_some_and(|(inner, _)| inner.is_str()) =>
            {
                Some(ComparisonEdit::Direct)
            },
            Some("path::PathBuf") if builtin(&other).as_deref() == Some("path::PathBuf") => {
                Some(ComparisonEdit::Dereference)
            },
            _ => None,
        }
    } else {
        None
    };
    Ok(Answer::BorrowedComparison(edit))
}
