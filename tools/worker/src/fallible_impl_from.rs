//! Confirm a standard From implementation contains a standard failure operation.
use ra_ap_hir::ModuleDef;
use ra_ap_syntax::{ast::HasName, AstNode, SourceFile, ast};
use whippy_evidence::{Answer, Reason, Span};

use crate::extraction::{Container, Sema, typed_container};

pub fn of(sema: &Sema<'_>, source: &SourceFile, span: Span) -> Result<Answer, Reason> {
    let implementation = crate::answer::node::<ast::Impl>(source, span).ok_or(Reason::NoNode)?;
    let trait_ = sema
        .to_def(&implementation)
        .and_then(|imp| imp.trait_ref(sema.db))
        .ok_or(Reason::Unresolved)?
        .trait_();
    let standard_from = trait_.name(sema.db).as_str() == "From"
        && crate::definition::builtin_path(sema.db, ModuleDef::Trait(trait_)).as_deref()
            == Some("convert::From");
    if !standard_from {
        return Ok(Answer::Holds(false));
    }
    let body = implementation
        .assoc_item_list()
        .ok_or(Reason::NoNode)?
        .assoc_items()
        .find_map(|item| match item {
            ast::AssocItem::Fn(f) if f.name().is_some_and(|name| name.text() == "from") => f.body(),
            _ => None,
        })
        .ok_or(Reason::NoNode)?;
    let mut failure = false;
    for node in body.syntax().descendants() {
        if !ast::MacroCall::can_cast(node.kind()) && !ast::MethodCallExpr::can_cast(node.kind()) {
            continue;
        }
        if node
            .ancestors()
            .skip(1)
            .take_while(|a| a != body.syntax())
            .any(|a| ast::ClosureExpr::can_cast(a.kind()) || ast::Item::can_cast(a.kind()))
        {
            continue;
        }
        if let Some(call) = ast::MacroCall::cast(node.clone()) {
            let name = call
                .path()
                .and_then(|path| path.segment())
                .and_then(|segment| segment.name_ref())
                .map(|name| name.text().to_string());
            if name.as_deref() == Some("panic") && {
                let item = sema.resolve_macro_call(&call).ok_or(Reason::Unresolved)?;
                item.module(sema.db).krate(sema.db).is_builtin(sema.db)
                    && matches!(
                        item.name(sema.db).as_str(),
                        "panic" | "panic_2015" | "panic_2021"
                    )
            } {
                failure = true;
                break;
            }
        }
        if let Some(call) = ast::MethodCallExpr::cast(node.clone())
            && call.name_ref().is_some_and(|name| name.text() == "unwrap")
            && let Some(receiver) = call.receiver()
            && {
                let ty = sema.type_of_expr(&receiver).ok_or(Reason::UnknownType)?;
                matches!(
                    typed_container(sema, &ty.original.strip_references()),
                    Some(Container::Option | Container::Result)
                )
            }
        {
            failure = true;
            break;
        }
    }
    Ok(Answer::Holds(failure))
}
