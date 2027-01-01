//! Confirm a standard From implementation contains a standard failure operation.
use ra_ap_hir::ModuleDef;
use ra_ap_syntax::{AstNode, SourceFile, ast};
use whippy_evidence::{Answer, Reason, Span};

use crate::extraction::{Container, Sema, typed_container};

pub fn of(sema: &Sema<'_>, source: &SourceFile, span: Span) -> Result<Answer, Reason> {
    let implementation = crate::answer::node::<ast::Impl>(source, span).ok_or(Reason::NoNode)?;
    let trait_path = implementation
        .trait_()
        .ok_or(Reason::NoNode)?
        .syntax()
        .text()
        .to_string();
    let trait_ = sema.resolve_trait(&trait_path).ok_or(Reason::Unresolved)?;
    let standard_from = trait_.name(sema.db).as_str() == "From"
        && crate::definition::builtin_path(sema.db, ModuleDef::Trait(trait_)).as_deref()
            == Some("convert::From");
    if !standard_from {
        return Ok(Answer::Holds(false));
    }
    let mut failure = false;
    for node in implementation.syntax().descendants() {
        if node.ancestors().skip(1).any(|ancestor| {
            ast::ClosureExpr::can_cast(ancestor.kind())
                || ast::Fn::cast(ancestor.clone())
                    .is_some_and(|function| function.name().is_none_or(|name| name.text() != "from"))
        }) {
            continue;
        }
        if let Some(call) = ast::MacroCall::cast(node.clone()) {
            let name = call
                .path()
                .and_then(|path| path.segment())
                .and_then(|segment| segment.name_ref())
                .map(|name| name.text().to_string());
            if name.as_deref() == Some("panic")
                && sema.resolve_macro_call(&call).is_some_and(|item| {
                    item.module(sema.db).krate(sema.db).is_builtin(sema.db)
                        && matches!(
                            item.name(sema.db).as_str(),
                            "panic" | "panic_2015" | "panic_2021"
                        )
                })
            {
                failure = true;
                break;
            }
        }
        if let Some(call) = ast::MethodCallExpr::cast(node.clone())
            && call.name_ref().is_some_and(|name| name.text() == "unwrap")
            && let Some(receiver) = call.receiver()
            && sema.type_of_expr(&receiver).is_some_and(|ty| {
                matches!(
                    typed_container(sema, &ty.original.strip_references()),
                    Some(Container::Option | Container::Result)
                )
            })
        {
            failure = true;
            break;
        }
    }
    Ok(Answer::Holds(failure))
}
