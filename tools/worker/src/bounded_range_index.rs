//! Resolve bounded loop indexes to a single standard collection.
use ra_ap_hir::{Local, PathResolution};
use ra_ap_syntax::{
    AstNode, SourceFile, SyntaxKind, SyntaxToken, ast,
    ast::{HasLoopBody, HasName, RangeItem},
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
            let Some((owner, name, row, use_, full_array)) =
                indexed_collection(sema, &path, binding, &loop_)
            else {
                return Ok(Answer::Holds(false));
            };
            if container
                .as_ref()
                .is_some_and(|(previous, previous_name, previous_row)| {
                    *previous != owner || *previous_name != name || *previous_row != row
                })
            {
                return Ok(Answer::Holds(false));
            }
            if use_ == RangeIndexUse::MultipleAxes {
                index_use = RangeIndexUse::MultipleAxes;
            }
            if full_array
                && index_use == RangeIndexUse::SingleAxis
                && use_ == RangeIndexUse::SingleAxis
            {
                index_use = RangeIndexUse::FullArrayRead;
            }
            container = Some((owner, name, row));
        }
    }
    let Some((owner, mut collection, rows)) = container else {
        return Ok(Answer::Holds(false));
    };
    if let PathResolution::Local(local_owner) = &owner {
        let declaration = local_owner.primary_source(sema.db);
        if declaration.source.file_id == sema.hir_file_for(body.syntax())
            && declaration.as_ident_pat().is_some_and(|pattern| {
                body.syntax()
                    .text_range()
                    .contains_range(pattern.syntax().text_range())
            })
        {
            return Ok(Answer::Holds(false));
        }
    }
    for token in body
        .syntax()
        .descendants_with_tokens()
        .filter_map(ra_ap_syntax::NodeOrToken::into_token)
        .filter(|token| {
            token.kind() == SyntaxKind::IDENT
                && collection
                    .split('.')
                    .next()
                    .is_some_and(|name| token.text() == name)
        })
    {
        let Some(tokens) = written_or_formatted(sema, token) else {
            return Ok(Answer::Holds(false));
        };
        for token in tokens {
            let Some(path) = token.parent_ancestors().find_map(ast::PathExpr::cast) else {
                continue;
            };
            if sema.resolve_path(&path.path().ok_or(Reason::NoNode)?) != Some(owner) {
                continue;
            }
            let Some(index) = path.syntax().ancestors().find_map(ast::IndexExpr::cast) else {
                return Ok(Answer::Holds(false));
            };
            if index
                .base()
                .and_then(crate::extraction::ungroup)
                .is_none_or(|base| base.syntax().text() != collection.as_str())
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
    loop_: &ast::ForExpr,
) -> Option<(
    PathResolution<'db>,
    String,
    Vec<String>,
    RangeIndexUse,
    bool,
)> {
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
            ast::Expr::PathExpr(path) => {
                let path = path.path()?;
                let name = path.as_single_name_ref()?.text().to_string();
                let owner = sema.resolve_path(&path)?;
                let named = matches!(
                    owner,
                    PathResolution::Def(
                        ra_ap_hir::ModuleDef::Const(_) | ra_ap_hir::ModuleDef::Static(_)
                    )
                );
                if !named && !matches!(owner, PathResolution::Local(_)) {
                    return None;
                }
                let full = named && rows.is_empty() && complete_array_read(sema, &index, loop_);
                return Some((owner, name, rows, index_use, full));
            },
            ast::Expr::FieldExpr(field) if rows.is_empty() => {
                field.name_ref()?.text().parse::<u32>().ok()?;
                let ast::Expr::PathExpr(root) = field.expr()? else {
                    return None;
                };
                root.path()?.as_single_name_ref()?;
                let owner = local(sema, ast::Expr::PathExpr(root))?;
                return Some((
                    PathResolution::Local(owner),
                    field.syntax().text().to_string(),
                    rows,
                    index_use,
                    complete_array_read(sema, &index, loop_),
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

fn complete_array_read(sema: &Sema<'_>, index: &ast::IndexExpr, loop_: &ast::ForExpr) -> bool {
    let Some(ast::Expr::RangeExpr(range)) = loop_.iterable() else {
        return false;
    };
    let Some(length) = index
        .base()
        .and_then(|base| sema.type_of_expr(&base))
        .and_then(|ty| ty.original.as_array(sema.db).map(|(_, len)| len))
    else {
        return false;
    };
    range.op_kind() == Some(ast::RangeOp::Exclusive)
        && range.start().is_some_and(|e| e.syntax().text() == "0")
        && range
            .end()
            .is_some_and(|e| e.syntax().text() == length.to_string().as_str())
        && index.syntax().parent().is_some_and(|parent| {
            ast::LetStmt::can_cast(parent.kind()) || ast::FormatArgsArg::can_cast(parent.kind())
        })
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
