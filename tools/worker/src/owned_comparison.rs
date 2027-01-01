use ra_ap_hir::{LangItem, ModuleDef, PathResolution, Semantics, Trait};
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
    let conversion = crate::answer::node::<ast::Expr>(source, conversion_span)
        .ok_or(Reason::NoNode)?;
    let other = crate::answer::node::<ast::Expr>(source, other_span).ok_or(Reason::NoNode)?;
    let (argument, function, is_owned_method) = match &conversion {
        ast::Expr::CallExpr(call) => {
            let ast::Expr::PathExpr(callee) = call.expr().ok_or(Reason::NoNode)? else {
                return Ok(Answer::BorrowedComparison(None));
            };
            let PathResolution::Def(ModuleDef::Function(function)) = sema
                .resolve_path(&callee.path().ok_or(Reason::NoNode)?)
                .ok_or(Reason::Unresolved)?
            else {
                return Ok(Answer::BorrowedComparison(None));
            };
            let Some(argument) = call.arg_list().and_then(|list| list.args().next()) else {
                return Ok(Answer::BorrowedComparison(None));
            };
            let canonical = function
                .canonical_path(sema.db, function.module(sema.db).krate(sema.db).edition(sema.db));
            if !function.module(sema.db).krate(sema.db).is_builtin(sema.db)
                || !matches!(canonical.as_deref(), Some("string::String::from" | "path::PathBuf::from"))
            {
                return Ok(Answer::BorrowedComparison(None));
            }
            (argument, function, false)
        }
        ast::Expr::MethodCallExpr(call) => {
            if call.name_ref().is_none_or(|name| name.text() != "to_owned")
                || call
                    .arg_list()
                    .is_none_or(|list| list.args().next().is_some())
            {
                return Ok(Answer::BorrowedComparison(None));
            }
            let function = sema.resolve_method_call(call).ok_or(Reason::Unresolved)?;
            if !crate::definition::builtin_trait_method(sema.db, function, "borrow::ToOwned") {
                return Ok(Answer::BorrowedComparison(None));
            }
            (call.receiver().ok_or(Reason::NoNode)?, function, true)
        }
        _ => return Ok(Answer::BorrowedComparison(None)),
    };
    let argument_type = sema
        .type_of_expr(&argument)
        .ok_or(Reason::UnknownType)?
        .original;
    let other_type = sema
        .type_of_expr(&other)
        .ok_or(Reason::UnknownType)?
        .original;
    if argument_type.contains_unknown() || other_type.contains_unknown() {
        return Err(Reason::UnknownType);
    }
    if is_owned_method {
        let receiver_type = argument_type.strip_references();
        if !receiver_type.is_char() || !other_type.is_char() {
            return Ok(Answer::BorrowedComparison(None));
        }
    } else if !argument_type
        .strip_references()
        .is_str()
        || !other_type.strip_references().is_str()
    {
        return Ok(Answer::BorrowedComparison(None));
    }
    let equality = Trait::lang(
        sema.db,
        function.module(sema.db).krate(sema.db),
        LangItem::PartialEq,
    )
    .ok_or(Reason::Unresolved)?;
    let implemented = |left: &ra_ap_hir::Ty, right: &ra_ap_hir::Ty| {
        left.impls_trait(sema.db, equality, std::slice::from_ref(right))
    };
    let directly_implemented = implemented(&argument_type, &other_type)
        || implemented(&other_type, &argument_type);
    if directly_implemented {
        return Ok(Answer::BorrowedComparison(Some(
            whippy_evidence::ComparisonEdit::Direct,
        )));
    }
    let dereferenced = argument_type
        .builtin_deref(true)
        .is_some_and(|deref_type| {
            implemented(&deref_type, &other_type) || implemented(&other_type, &deref_type)
        });
    Ok(Answer::BorrowedComparison(dereferenced.then_some(
        whippy_evidence::ComparisonEdit::Dereference,
    )))
}
