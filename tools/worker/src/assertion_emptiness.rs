//! Resolve the condition of a directly written core assertion.
use ra_ap_hir::{LangItem, Semantics, Trait, Type};
use ra_ap_ide_db::RootDatabase;
use ra_ap_syntax::{ast, AstNode, SourceFile};
use whippy_evidence::{Answer, Reason, Span};

type Sema<'db> = Semantics<'db, RootDatabase>;

pub fn of(sema: &Sema<'_>, source: &SourceFile, span: Span) -> Result<Answer, Reason> {
    let call = crate::answer::node::<ast::MacroCall>(source, span).ok_or(Reason::NoNode)?;
    let Some(token) = crate::assertion_condition::method(sema, &call)? else {
        return Ok(Answer::Holds(false));
    };
    let matches = sema.descend_into_macros(token).into_iter().any(|expanded| {
        if expanded.text() != "is_empty" {
            return false;
        }
        let Some(method) = expanded
            .parent()
            .and_then(|name| name.parent())
            .and_then(ast::MethodCallExpr::cast)
        else {
            return false;
        };
        let Some(implementation) = sema.resolve_method_call(&method) else {
            return false;
        };
        implementation
            .module(sema.db)
            .krate(sema.db)
            .is_builtin(sema.db)
            && method
                .receiver()
                .is_some_and(|receiver| printable(sema, &receiver))
    });
    Ok(Answer::Holds(matches))
}

fn printable(sema: &Sema<'_>, receiver: &ast::Expr) -> bool {
    let Some(info) = sema.type_of_expr(receiver) else {
        return false;
    };
    let ty = info.original.strip_references();
    if ty.is_str() || crate::collection_use::standard(sema, &ty, &["string::String"]) {
        return true;
    }
    let element = if crate::collection_use::standard(sema, &ty, &["vec::Vec"]) {
        ty.type_arguments().next()
    } else if ty.is_array() {
        ty.as_array(sema.db)
            .map(|(element, _)| element)
            .or_else(|| info.adjusted().strip_references().as_slice())
    } else {
        ty.as_slice()
    };
    let Some(element) = element else {
        return false;
    };
    if element.contains_unknown() {
        return false;
    }
    implements_printing_traits(sema, receiver, &element).unwrap_or(false)
}

fn implements_printing_traits<'db>(
    sema: &Sema<'db>,
    receiver: &ast::Expr,
    element: &Type<'db>,
) -> Option<bool> {
    let scope = sema.scope(receiver.syntax())?;
    let debug = Trait::lang(sema.db, scope.krate(), LangItem::Debug)?;
    let partial_eq = Trait::lang(sema.db, scope.krate(), LangItem::PartialEq)?;
    Some(
        element.impls_trait(sema.db, debug, &[])
            && element.impls_trait(sema.db, partial_eq, std::slice::from_ref(element)),
    )
}
