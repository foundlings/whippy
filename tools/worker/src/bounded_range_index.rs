//! Resolve bounded loop indexes to a single standard collection.
use ra_ap_hir::Local;
use ra_ap_syntax::{
    AstNode, SourceFile, SyntaxKind, SyntaxToken, ast,
    ast::{HasLoopBody, HasName},
};
use whippy_evidence::{Answer, RangeIndexUse, Reason, Span};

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
    let mut index_use = RangeIndexUse::SingleAxis;
    for token in body
        .syntax()
        .descendants_with_tokens()
        .filter_map(ra_ap_syntax::NodeOrToken::into_token)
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
            // A separate formatting argument reads the binding without
            // selecting another collection or changing the subscript.
            if path
                .syntax()
                .parent()
                .is_some_and(|node| ast::FormatArgsArg::can_cast(node.kind()))
            {
                index_use = RangeIndexUse::MultipleAxes;
                continue;
            }
            let Some((owner, name, row, use_)) = indexed_collection(sema, &path, binding) else {
                return Ok(Answer::Holds(false));
            };
            if container
                .as_ref()
                .is_some_and(|(previous, _, previous_row)| {
                    *previous != owner || *previous_row != row
                })
            {
                return Ok(Answer::Holds(false));
            }
            if use_ == RangeIndexUse::MultipleAxes {
                index_use = use_;
            }
            container = Some((owner, name, row));
        }
    }
    let Some((owner, mut collection, rows)) = container else {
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
        .filter_map(ra_ap_syntax::NodeOrToken::into_token)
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
    for row in rows.into_iter().rev() {
        collection.push('[');
        collection.push_str(&row);
        collection.push(']');
    }
    Ok(Answer::BoundedRangeIndex {
        binding: binding_name.text().to_string(),
        collection,
        index_use,
    })
}

fn indexed_collection<'db>(
    sema: &Sema<'db>,
    path: &ast::PathExpr,
    binding: Local<'db>,
) -> Option<(Local<'db>, String, Vec<String>, RangeIndexUse)> {
    let parent = path
        .syntax()
        .ancestors()
        .skip(1)
        .find(|node| !ast::ParenExpr::can_cast(node.kind()))?;
    let mut index = ast::IndexExpr::cast(parent)?;
    let subscript = index.index().and_then(crate::extraction::ungroup)?;
    if subscript.syntax() != path.syntax() {
        return None;
    }
    let mut rows = Vec::new();
    let mut index_use = RangeIndexUse::SingleAxis;
    loop {
        let base = index.base().and_then(crate::extraction::ungroup)?;
        let ty = sema.type_of_expr(&base)?.original.strip_references();
        if !ty.is_slice()
            && !ty.is_array()
            && builtin_type(sema, &ty).as_deref() != Some("vec::Vec")
        {
            return None;
        }
        #[expect(
            clippy::wildcard_enum_match_arm,
            reason = "Only path and nested index bases identify a collection"
        )]
        match base {
            ast::Expr::PathExpr(base) => {
                let name = base.path()?.as_single_name_ref()?.text().to_string();
                return Some((
                    local(sema, ast::Expr::PathExpr(base))?,
                    name,
                    rows,
                    index_use,
                ));
            },
            ast::Expr::IndexExpr(inner) => {
                let selector = inner.index().and_then(crate::extraction::ungroup)?;
                #[expect(
                    clippy::wildcard_enum_match_arm,
                    reason = "Unknown selectors do not establish an indexed axis"
                )]
                match selector {
                    ast::Expr::Literal(literal) if index_use == RangeIndexUse::SingleAxis => {
                        rows.push(literal.syntax().text().to_string());
                    },
                    ast::Expr::PathExpr(path) => {
                        if local(sema, ast::Expr::PathExpr(path)) != Some(binding) {
                            return None;
                        }
                        rows.clear();
                        index_use = RangeIndexUse::MultipleAxes;
                    },
                    _ => return None,
                }
                index = inner;
            },
            _ => return None,
        }
    }
}

pub(crate) fn written_or_formatted(
    sema: &Sema<'_>,
    token: SyntaxToken,
) -> Option<Vec<SyntaxToken>> {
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
