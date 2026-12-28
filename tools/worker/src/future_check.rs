use crate::{answer::node, extraction::Sema};
use ra_ap_hir::{LangItem, ModuleDef, Trait};
use ra_ap_syntax::{SourceFile, ast};
use whippy_evidence::{Answer, FutureCheck, Reason, Span};

pub fn of(
    sema: &Sema<'_>,
    source: &SourceFile,
    span: Span,
    check: FutureCheck,
) -> Result<Answer, Reason> {
    match check {
        FutureCheck::FunctionReturn => {
            let written = node::<ast::Type>(source, span).ok_or(Reason::NoNode)?;
            let ty = sema.resolve_type(&written).ok_or(Reason::UnknownType)?;
            let scope = sema.scope(written.syntax()).ok_or(Reason::Unresolved)?;
            let future = Trait::lang(sema.db, scope.krate(), LangItem::Future)
                .ok_or(Reason::Unresolved)?;
            Ok(Answer::Holds(
                !ty.contains_unknown() && ty.impls_trait(sema.db, future, &[]),
            ))
        },
        FutureCheck::Expression => {
            let expression = node::<ast::Expr>(source, span).ok_or(Reason::NoNode)?;
            let info = sema.type_of_expr(&expression).ok_or(Reason::UnknownType)?;
            let scope = sema.scope(expression.syntax()).ok_or(Reason::Unresolved)?;
            let future = Trait::lang(sema.db, scope.krate(), LangItem::Future)
                .ok_or(Reason::Unresolved)?;
            Ok(Answer::Holds(
                !info.original.contains_unknown() && info.original.impls_trait(sema.db, future, &[]),
            ))
        },
        FutureCheck::WakeImplementation => {
            let implementation = node::<ast::Impl>(source, span).ok_or(Reason::NoNode)?;
            let resolved = sema.to_def(&implementation).ok_or(Reason::Unresolved)?;
            let trait_ = resolved.trait_(sema.db).ok_or(Reason::Unresolved)?;
            let path = crate::definition::builtin_path(sema.db, ModuleDef::Trait(trait_));
            Ok(Answer::Holds(path.as_deref() == Some("task::Wake")))
        },
        FutureCheck::WakerClone => {
            let call = node::<ast::MethodCallExpr>(source, span).ok_or(Reason::NoNode)?;
            let function = sema.resolve_method_call(&call).ok_or(Reason::Unresolved)?;
            Ok(Answer::Holds(crate::definition::builtin_trait_method(
                sema.db,
                function,
                "clone::Clone",
            )))
        },
    }
}
