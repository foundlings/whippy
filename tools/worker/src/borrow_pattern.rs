//! Validate all uses of a shared reference binding before removing its ref.
use crate::extraction::Sema;
use ra_ap_hir::{Adjust, PathResolution};
use ra_ap_syntax::{
    AstNode, SourceFile, SyntaxNode, SyntaxKind,
    ast::{self, HasName},
};
use whippy_evidence::{Answer, Reason, Span};

pub fn of(sema: &Sema<'_>, source: &SourceFile, span: Span) -> Result<Answer, Reason> {
    let token = source
        .syntax()
        .token_at_offset(span.start.into())
        .right_biased()
        .ok_or(Reason::NoNode)?;
    let mut pats = sema
        .descend_into_macros(token)
        .into_iter()
        .filter_map(|t| t.parent().and_then(ast::IdentPat::cast));
    let Some(pat) = pats.next() else {
        return Ok(Answer::Holds(false));
    };
    if pats.next().is_some() || pat.ref_token().is_none() || pat.mut_token().is_some() {
        return Ok(Answer::Holds(false));
    }
    let ty = sema
        .type_of_binding_in_pat(&pat)
        .ok_or(Reason::UnknownType)?;
    let Some(inner) = ty.as_reference_inner() else {
        return Ok(Answer::Holds(false));
    };
    if !inner.is_reference() || inner.is_mutable_reference() || inner.contains_unknown() {
        return Ok(Answer::Holds(false));
    }
    let local = sema.to_def(&pat).ok_or(Reason::Unresolved)?;
    let name = pat.name().ok_or(Reason::NoNode)?.to_string();
    let scope = pat
        .syntax()
        .ancestors()
        .find(|a| {
            matches!(
                a.kind(),
                SyntaxKind::MATCH_ARM
                    | SyntaxKind::FN
                    | SyntaxKind::CLOSURE_EXPR
                    | SyntaxKind::STMT_LIST
                    | SyntaxKind::IF_EXPR
            )
        })
        .ok_or(Reason::NoNode)?;
    let mut edits = Vec::new();
    let mut used = false;
    let mut add = |node: &SyntaxNode| -> Result<(), Reason> {
        let original = sema.original_range_opt(node).ok_or(Reason::NoNode)?;
        if original.file_id != sema.original_range(source.syntax()).file_id {
            return Err(Reason::NoNode);
        }
        edits.push(Span {
            start: original.range.start().into(),
            end: original.range.end().into(),
        });
        Ok(())
    };
    for token in scope
        .descendants_with_tokens()
        .filter_map(ra_ap_syntax::NodeOrToken::into_token)
        .filter(|t| t.text() == name.as_str())
    {
        for expanded in sema.descend_into_macros(token) {
            let parent = expanded.parent().ok_or(Reason::NoNode)?;
            if let Some(other) = parent.parent().and_then(ast::IdentPat::cast) {
                if sema.to_def(&other) == Some(local) {
                    if other.ref_token().is_none() || other.mut_token().is_some() {
                        return Ok(Answer::Holds(false));
                    }
                    add(other.syntax())?;
                }
                continue;
            }
            let Some(path) = parent.ancestors().find_map(ast::PathExpr::cast) else {
                continue;
            };
            if !matches!(sema.resolve_path(&path.path().ok_or(Reason::NoNode)?),Some(PathResolution::Local(id)) if id==local)
            {
                continue;
            }
            used = true;
            let outer = path.syntax().parent().ok_or(Reason::NoNode)?;
            if let Some(prefix) = ast::PrefixExpr::cast(outer.clone())
                && prefix.op_kind() == Some(ast::UnaryOp::Deref)
            {
                // A macro can supply the star around a captured argument.
                // The caller cannot remove that star by editing the binding.
                if sema.hir_file_for(prefix.syntax()).is_macro()
                    && sema.original_range_opt(prefix.syntax()).is_none()
                {
                    return Ok(Answer::Holds(false));
                }
                add(prefix.syntax())?;
                continue;
            }
            let expr = ast::Expr::PathExpr(path);
            let steps = sema.expr_adjustments(&expr).ok_or(Reason::UnknownType)?;
            let count = steps
                .iter()
                .take_while(|s| matches!(s.kind, Adjust::Deref(None)))
                .count();
            if count < 2 && !(count == 1 && ast::FieldExpr::can_cast(outer.kind())) {
                return Ok(Answer::Holds(false));
            }
        }
    }
    edits.sort_by_key(|e| e.start);
    if !used
        || edits.first() != Some(&span)
        || edits
            .windows(2)
            .any(|pair| matches!(pair,[a,b] if a.end>b.start))
    {
        return Ok(Answer::Holds(false));
    }
    Ok(Answer::Spans(edits))
}
