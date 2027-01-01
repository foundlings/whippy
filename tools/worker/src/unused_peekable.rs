use crate::{answer::node, extraction::Sema};
use ra_ap_hir::{ModuleDef, PathResolution};
use ra_ap_syntax::{AstNode, SourceFile, ast};
use whippy_evidence::{Answer, Reason, Span};

pub fn of(sema: &Sema<'_>, source: &SourceFile, span: Span) -> Result<Answer, Reason> {
    let statement = node::<ast::LetStmt>(source, span).ok_or(Reason::NoNode)?;
    let Some(ast::Pat::IdentPat(binding)) = statement.pat() else {
        return Ok(Answer::Holds(false));
    };
    let local = sema.to_def(&binding).ok_or(Reason::Unresolved)?;
    let ty = local.ty(sema.db);
    let Some(adt) = ty.as_adt() else {
        return Ok(Answer::Holds(false));
    };
    if crate::definition::builtin_path(sema.db, ModuleDef::Adt(adt)).as_deref()
        != Some("iter::adapters::peekable::Peekable")
    {
        return Ok(Answer::Holds(false));
    }
    let Some(block) = statement
        .syntax()
        .ancestors()
        .skip(1)
        .find_map(ast::BlockExpr::cast)
    else {
        return Ok(Answer::Holds(false));
    };
    let Some(list) = block.stmt_list() else {
        return Ok(Answer::Holds(false));
    };
    let statements: Vec<_> = list.statements().collect();
    let Some(index) = statements
        .iter()
        .position(|candidate| candidate.syntax() == statement.syntax())
    else {
        return Ok(Answer::Holds(false));
    };
    if index + 1 == statements.len() && block.tail_expr().is_none() {
        return Ok(Answer::Holds(false));
    }
    let binding_name = binding.name().ok_or(Reason::NoNode)?.text().to_string();
    let mut saw_iterator_use = false;
    for path in block.syntax().descendants().filter_map(ast::PathExpr::cast) {
        let Some(written) = path.path() else { continue };
        if !written.as_single_name_ref().is_some_and(|name| name.text() == binding_name) {
            continue;
        }
        if sema.resolve_path(&written) != Some(PathResolution::Local(local)) {
            continue;
        }
        let Some(call) = path.syntax().ancestors().skip(1).find_map(ast::MethodCallExpr::cast) else {
            return Ok(Answer::Holds(false));
        };
        let method = call.name_ref().ok_or(Reason::NoNode)?.text();
        if matches!(method, "peek" | "peek_mut" | "next_if" | "next_if_eq") {
            return Ok(Answer::Holds(false));
        }
        if method != "next" && method != "by_ref" {
            return Ok(Answer::Holds(false));
        }
        if method == "by_ref" {
            continue;
        }
        // Iterator use alone leaves the Peekable wrapper unnecessary.
        saw_iterator_use = true;
    }
    Ok(Answer::Holds(saw_iterator_use))
}
