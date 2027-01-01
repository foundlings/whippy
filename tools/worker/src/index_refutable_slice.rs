//! Resolve immutable indexed reads inside a written if-let body.
use crate::{answer::node, bounded_range_index::written_or_formatted, extraction::Sema};
use ra_ap_hir::PathResolution;
use ra_ap_syntax::{AstNode, NodeOrToken, SourceFile, ast, ast::HasName};
use whippy_evidence::{Answer, IndexRefutableSliceEvidence, IndexRefutableSliceUse, Reason, Span};

pub fn of(sema: &Sema<'_>, source: &SourceFile, span: Span) -> Result<Answer, Reason> {
    let binding = node::<ast::IdentPat>(source, span).ok_or(Reason::NoNode)?;
    let name = binding.name().ok_or(Reason::NoNode)?.to_string();
    let local = sema.to_def(&binding).ok_or(Reason::Unresolved)?;
    let ty = local.ty(sema.db);
    if ty.contains_unknown() {
        return Err(Reason::UnknownType);
    }
    let sequence = ty.strip_references();
    let Some(element) = sequence
        .as_array(sema.db)
        .map(|(element, _)| element)
        .or_else(|| sequence.as_slice())
    else {
        return Ok(Answer::IndexRefutableSlice(None));
    };
    let needs_ref =
        !(ty.is_reference() && binding.ref_token().is_none()) && !element.is_copy(sema.db);
    let body = binding
        .syntax()
        .ancestors()
        .find_map(ast::IfExpr::cast)
        .and_then(|branch| branch.then_branch())
        .ok_or(Reason::NoNode)?;
    let mut uses = Vec::new();
    for token in body
        .syntax()
        .descendants_with_tokens()
        .filter_map(NodeOrToken::into_token)
        .filter(|token| token.text() == name.as_str())
    {
        let formatted = token
            .parent_ancestors()
            .any(|node| ast::TokenTree::can_cast(node.kind()));
        for expanded in written_or_formatted(sema, token).ok_or(Reason::Unresolved)? {
            let Some(path) = expanded.parent_ancestors().find_map(ast::PathExpr::cast) else {
                continue;
            };
            let resolved = sema
                .resolve_path(&path.path().ok_or(Reason::NoNode)?)
                .ok_or(Reason::Unresolved)?;
            if !matches!(resolved, PathResolution::Local(found) if found == local) {
                continue;
            }
            let Some(index) = path.syntax().parent().and_then(ast::IndexExpr::cast) else {
                return Ok(Answer::IndexRefutableSlice(None));
            };
            let parent = index.syntax().parent().ok_or(Reason::NoNode)?;
            let borrowed =
                ast::RefExpr::cast(parent.clone()).is_some_and(|r| r.mut_token().is_none());
            if !(borrowed || formatted && ast::FormatArgsArg::can_cast(parent.kind())) {
                return Ok(Answer::IndexRefutableSlice(None));
            }
            let Some(ast::Expr::Literal(value)) = index.index() else {
                return Ok(Answer::IndexRefutableSlice(None));
            };
            let value = value
                .to_string()
                .parse()
                .map_err(|_| Reason::InvalidLiteral)?;
            let original = sema
                .original_range_opt(index.syntax())
                .ok_or(Reason::NoNode)?;
            if original.file_id != sema.original_range(source.syntax()).file_id {
                return Err(Reason::NoNode);
            }
            uses.push(IndexRefutableSliceUse {
                index: value,
                range: Span {
                    start: original.range.start().into(),
                    end: original.range.end().into(),
                },
            });
        }
    }
    Ok(Answer::IndexRefutableSlice((!uses.is_empty()).then_some(
        IndexRefutableSliceEvidence { needs_ref, uses },
    )))
}
