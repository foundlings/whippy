//! Resolve bounded loop indexes to a single standard collection.
use ra_ap_hir::Local;
use ra_ap_syntax::{
    AstNode, SourceFile, SyntaxKind, SyntaxToken, ast,
    ast::{HasLoopBody, HasName},
};
use whippy_evidence::{Answer, Reason, Span};

use crate::{
    answer::node,
    extraction::{Sema, local},
    implicit_clone::builtin_type,
};

pub(crate) fn of(sema: &Sema<'_>, source: &SourceFile, span: Span) -> Result<Answer, Reason> {
    let loop_ = node::<ast::ForExpr>(source, span).ok_or(Reason::NoNode)?;
    let Some(ast::Pat::IdentPat(pattern)) = loop_.pat() else {
        return Ok(Answer::Holds(false));
    };
    let binding = sema.to_def(&pattern).ok_or(Reason::Unresolved)?;
    let binding_name = pattern.name().ok_or(Reason::NoNode)?;
    let body = loop_.loop_body().ok_or(Reason::NoNode)?;
    let mut container = None;
    for token in body
        .syntax()
        .descendants_with_tokens()
        .filter_map(|part| part.into_token())
        .filter(|token| token.kind() == SyntaxKind::IDENT && token.text() == binding_name.text())
    {
        let Some(tokens) = written_or_formatted(sema, token) else {
            return Ok(Answer::Holds(false));
        };
        for token in tokens {
            let Some(path) = token.parent_ancestors().find_map(ast::PathExpr::cast) else {
                continue;
            };
            if local(sema, ast::Expr::PathExpr(path.clone())) != Some(binding) {
                continue;
            }
            let Some((owner, name)) = indexed_collection(sema, &path) else {
                return Ok(Answer::Holds(false));
            };
            if container
                .as_ref()
                .is_some_and(|(previous, _)| *previous != owner)
            {
                return Ok(Answer::Holds(false));
            }
            container = Some((owner, name));
        }
    }
    let Some((owner, collection)) = container else {
        return Ok(Answer::Holds(false));
    };
    let declaration = owner.primary_source(sema.db);
    if declaration.source.file_id == sema.hir_file_for(body.syntax())
        && declaration.as_ident_pat().is_some_and(|pattern| {
            body.syntax()
                .text_range()
                .contains_range(pattern.syntax().text_range())
        })
    {
        return Ok(Answer::Holds(false));
    }
    for token in body
        .syntax()
        .descendants_with_tokens()
        .filter_map(|part| part.into_token())
        .filter(|token| token.kind() == SyntaxKind::IDENT && token.text() == collection)
    {
        let Some(tokens) = written_or_formatted(sema, token) else {
            return Ok(Answer::Holds(false));
        };
        for token in tokens {
            let Some(path) = token.parent_ancestors().find_map(ast::PathExpr::cast) else {
                continue;
            };
            if local(sema, ast::Expr::PathExpr(path.clone())) != Some(owner) {
                continue;
            }
            let Some(index) = path
                .syntax()
                .ancestors()
                .skip(1)
                .find(|node| !ast::ParenExpr::can_cast(node.kind()))
                .and_then(ast::IndexExpr::cast)
            else {
                return Ok(Answer::Holds(false));
            };
            if index
                .base()
                .and_then(crate::extraction::ungroup)
                .is_none_or(|base| base.syntax() != path.syntax())
            {
                return Ok(Answer::Holds(false));
            }
        }
    }
    Ok(Answer::BoundedRangeIndex {
        binding: binding_name.text().to_string(),
        collection,
    })
}

fn indexed_collection<'db>(sema: &Sema<'db>, path: &ast::PathExpr) -> Option<(Local<'db>, String)> {
    let parent = path
        .syntax()
        .ancestors()
        .skip(1)
        .find(|node| !ast::ParenExpr::can_cast(node.kind()))?;
    let index = ast::IndexExpr::cast(parent)?;
    let subscript = index.index().and_then(crate::extraction::ungroup)?;
    if subscript.syntax() != path.syntax() {
        return None;
    }
    let base = index.base().and_then(crate::extraction::ungroup)?;
    let ty = sema.type_of_expr(&base)?.original.strip_references();
    if !ty.is_slice() && !ty.is_array() && builtin_type(sema, &ty).as_deref() != Some("vec::Vec") {
        return None;
    }
    let ast::Expr::PathExpr(base) = base else {
        return None;
    };
    let name = base.path()?.as_single_name_ref()?.text().to_string();
    Some((local(sema, ast::Expr::PathExpr(base))?, name))
}

fn written_or_formatted(sema: &Sema<'_>, token: SyntaxToken) -> Option<Vec<SyntaxToken>> {
    if !token
        .parent_ancestors()
        .any(|node| ast::TokenTree::can_cast(node.kind()))
    {
        return Some(vec![token]);
    }
    let call = token.parent_ancestors().find_map(ast::MacroCall::cast)?;
    let item = sema.resolve_macro_call(&call)?;
    let db = sema.db;
    if !item.module(db).krate(db).is_builtin(db)
        || !matches!(
            item.name(db).as_str(),
            "println" | "print" | "eprintln" | "eprint" | "format" | "format_args"
        )
    {
        return None;
    }
    let expanded: Vec<_> = sema.descend_into_macros(token).into_iter().collect();
    (!expanded.is_empty()
        && expanded.iter().all(|token| {
            token
                .parent()
                .is_some_and(|node| !ast::TokenTree::can_cast(node.kind()))
        }))
    .then_some(expanded)
}
