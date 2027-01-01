//! Prove that a collected iterator contains owned standard strings.
use crate::{answer::node, definition};
use crate::iterator_maps::canonical_type;
use ra_ap_syntax::{AstNode, SourceFile, ast, ast::HasArgList};
use whippy_evidence::{Answer, Reason, Span};

use crate::extraction::Sema;

pub fn of(sema: &Sema<'_>, source: &SourceFile, span: Span) -> Result<Answer, Reason> {
    let collect = node::<ast::MethodCallExpr>(source, span).ok_or(Reason::NoNode)?;
    if !collect
        .name_ref()
        .is_some_and(|name| name.text() == "collect")
        || collect
            .arg_list()
            .ok_or(Reason::NoNode)?
            .args()
            .next()
            .is_some()
    {
        return Ok(Answer::Holds(false));
    }
    let method = sema
        .resolve_method_call(&collect)
        .ok_or(Reason::Unresolved)?;
    if !definition::builtin_trait_method(sema.db, method, "iter::traits::iterator::Iterator") {
        return Ok(Answer::Holds(false));
    }
    let join = collect
        .syntax()
        .ancestors()
        .skip(1)
        .find_map(ast::MethodCallExpr::cast)
        .ok_or(Reason::NoNode)?;
    let selected = sema.resolve_method_call(&join).ok_or(Reason::Unresolved)?;
    if !selected.module(sema.db).krate(sema.db).is_builtin(sema.db) {
        return Ok(Answer::Holds(false));
    }
    let result = sema
        .type_of_expr(&ast::Expr::MethodCallExpr(collect))
        .ok_or(Reason::UnknownType)?
        .original;
    if !canonical_type(sema, &result, "vec::Vec") {
        return Ok(Answer::Holds(false));
    }
    let element = result.type_arguments().next().ok_or(Reason::UnknownType)?;
    Ok(Answer::Holds(canonical_type(
        sema,
        &element,
        "string::String",
    )))
}
