//! Check whether a written loop can keep its iterator items borrowed.
use ra_ap_hir::{Access, AsAssocItem, AssocItemContainer, Function, Local};
use ra_ap_syntax::{
    AstNode, SyntaxKind, ast,
    ast::{HasLoopBody, HasName},
};
use whippy_evidence::Reason;

use crate::{
    definition::builtin_trait_method,
    extraction::{Sema, local},
};

pub(crate) fn check(
    sema: &Sema<'_>,
    call: &ast::MethodCallExpr,
    function: Function,
) -> Result<bool, Reason> {
    if !builtin_trait_method(sema.db, function, "iter::traits::iterator::Iterator") {
        return Ok(false);
    }
    let Some(ast::Expr::MethodCallExpr(iter)) = call.receiver() else {
        return Ok(false);
    };
    let iter_function = sema.resolve_method_call(&iter).ok_or(Reason::Unresolved)?;
    let Some(AssocItemContainer::Impl(owner)) = iter_function
        .as_assoc_item(sema.db)
        .map(|item| item.container(sema.db))
    else {
        return Ok(false);
    };
    if iter_function.name(sema.db).as_str() != "iter"
        || !iter_function
            .module(sema.db)
            .krate(sema.db)
            .is_builtin(sema.db)
        || !owner.self_ty(sema.db).is_slice()
        || !iter
            .receiver()
            .and_then(|source| local(sema, source))
            .is_some_and(|source| !source.is_mut(sema.db))
    {
        return Ok(false);
    }
    let Some(loop_) = call
        .syntax()
        .ancestors()
        .skip(1)
        .find(|node| !ast::ParenExpr::can_cast(node.kind()))
        .and_then(ast::ForExpr::cast)
    else {
        return Ok(false);
    };
    let pattern = loop_.pat().ok_or(Reason::NoNode)?;
    let body = loop_.loop_body().ok_or(Reason::NoNode)?;
    if body.syntax().descendants().any(|node| {
        ast::ClosureExpr::cast(node.clone()).is_some_and(|closure| closure.move_token().is_some())
            || ast::BlockExpr::cast(node).is_some_and(|block| block.move_token().is_some())
    }) {
        return Ok(false);
    }
    if !pattern.syntax().descendants().all(|node| {
        ast::TuplePat::can_cast(node.kind())
            || ast::IdentPat::can_cast(node.kind())
            || ast::WildcardPat::can_cast(node.kind())
            || ast::Name::can_cast(node.kind())
    }) {
        return Ok(false);
    }
    for binding in pattern
        .syntax()
        .descendants()
        .filter_map(ast::IdentPat::cast)
    {
        if binding.ref_token().is_some() || binding.mut_token().is_some() {
            return Ok(false);
        }
        let binding_local = sema.to_def(&binding).ok_or(Reason::Unresolved)?;
        let name = binding.name().ok_or(Reason::NoNode)?;
        if !body
            .syntax()
            .descendants_with_tokens()
            .filter_map(ra_ap_syntax::NodeOrToken::into_token)
            .filter(|token| token.kind() == SyntaxKind::IDENT && token.text() == name.text())
            .all(|token| shared_use(sema, token, binding_local))
        {
            return Ok(false);
        }
    }
    Ok(true)
}

fn shared_use(sema: &Sema<'_>, token: ra_ap_syntax::SyntaxToken, binding: Local<'_>) -> bool {
    let mut ancestors = token.parent_ancestors();
    let Some(node) = ancestors.next() else {
        return false;
    };
    if let Some(call) = ancestors.find_map(ast::MacroCall::cast) {
        if !sema.resolve_macro_call(&call).is_some_and(|item| {
            item.module(sema.db).krate(sema.db).is_builtin(sema.db)
                && matches!(
                    item.name(sema.db).as_str(),
                    "println" | "print" | "eprintln" | "eprint" | "format" | "format_args"
                )
        }) {
            return false;
        }
        return sema.descend_into_macros(token).into_iter().all(|expanded| {
            !expanded
                .parent()
                .is_some_and(|node| ast::TokenTree::can_cast(node.kind()))
                && expanded
                    .parent_ancestors()
                    .find_map(ast::PathExpr::cast)
                    .is_none_or(|path| shared_path(sema, &path, binding))
        });
    }
    node.ancestors()
        .take_while(|node| {
            ast::NameRef::can_cast(node.kind())
                || ast::PathSegment::can_cast(node.kind())
                || ast::Path::can_cast(node.kind())
                || ast::PathExpr::can_cast(node.kind())
        })
        .find_map(ast::PathExpr::cast)
        .is_none_or(|path| shared_path(sema, &path, binding))
}

fn shared_path(sema: &Sema<'_>, path: &ast::PathExpr, binding: Local<'_>) -> bool {
    if local(sema, ast::Expr::PathExpr(path.clone())) != Some(binding) {
        return true;
    }
    let Some(parent) = path
        .syntax()
        .ancestors()
        .skip(1)
        .find(|node| !ast::ParenExpr::can_cast(node.kind()))
    else {
        return false;
    };
    if ast::FormatArgsArg::can_cast(parent.kind()) {
        return true;
    }
    if let Some(reference) = ast::RefExpr::cast(parent.clone()) {
        return reference.mut_token().is_none() && reference.raw_token().is_none();
    }
    ast::MethodCallExpr::cast(parent).is_some_and(|call| {
        call.receiver().is_some_and(|receiver| {
            receiver
                .syntax()
                .text_range()
                .contains_range(path.syntax().text_range())
        }) && sema
            .resolve_method_call(&call)
            .and_then(|function| function.self_param(sema.db))
            .is_some_and(|receiver| receiver.access(sema.db) == Access::Shared)
    })
}
