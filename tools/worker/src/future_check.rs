use ra_ap_syntax::AstNode as _;
use crate::{answer::node, extraction::Sema};
use ra_ap_hir::{LangItem, ModuleDef, PathResolution, Trait};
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
            let ast::Type::ImplTraitType(opaque) = &written else {
                return Ok(Answer::Holds(false));
            };
            let scope = sema.scope(written.syntax()).ok_or(Reason::Unresolved)?;
            let future =
                Trait::lang(sema.db, scope.krate(), LangItem::Future).ok_or(Reason::Unresolved)?;
            let holds = opaque.type_bound_list().is_some_and(|list| {
                list.bounds().any(|bound| {
                    bound.for_binder().is_none()
                        && matches!(bound.ty(), Some(ast::Type::PathType(path_type))
                            if path_type.path().and_then(|path| sema.resolve_path(&path))
                                == Some(PathResolution::Def(ModuleDef::Trait(future))))
                })
            });
            Ok(Answer::Holds(holds))
        },
        FutureCheck::Expression => {
            let expression = node::<ast::Expr>(source, span).ok_or(Reason::NoNode)?;
            let info = sema.type_of_expr(&expression).ok_or(Reason::UnknownType)?;
            let scope = sema.scope(expression.syntax()).ok_or(Reason::Unresolved)?;
            let future =
                Trait::lang(sema.db, scope.krate(), LangItem::Future).ok_or(Reason::Unresolved)?;
            if info.original.contains_unknown() {
                return Err(Reason::UnknownType);
            }
            Ok(Answer::Holds(info.original.impls_trait(
                sema.db,
                future,
                &[],
            )))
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
            let receiver = call.receiver().ok_or(Reason::NoNode)?;
            let info = sema.type_of_expr(&receiver).ok_or(Reason::UnknownType)?;
            let is_waker = info
                .original
                .strip_references()
                .as_adt()
                .is_some_and(|adt| {
                    matches!(
                        crate::definition::builtin_path(sema.db, ModuleDef::Adt(adt)).as_deref(),
                        Some("task::wake::Waker" | "task::Waker")
                    )
                });
            Ok(Answer::Holds(
                is_waker
                    && crate::definition::builtin_trait_method(sema.db, function, "clone::Clone"),
            ))
        },
    }
}
