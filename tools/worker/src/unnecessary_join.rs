//! Prove that a collected iterator contains owned standard strings.
use crate::{answer::node, definition};
use ra_ap_hir::ModuleDef;
use ra_ap_syntax::{SourceFile, ast, ast::HasArgList};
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
    let result = sema
        .type_of_expr(&ast::Expr::MethodCallExpr(collect))
        .ok_or(Reason::UnknownType)?
        .original
        .strip_references();
    let Some(adt) = result.as_adt() else {
        return Ok(Answer::Holds(false));
    };
    if definition::builtin_path(sema.db, ModuleDef::Adt(adt)).as_deref() != Some("vec::Vec") {
        return Ok(Answer::Holds(false));
    }
    let element = result.type_arguments().next().ok_or(Reason::UnknownType)?;
    let Some(string) = element.as_adt() else {
        return Ok(Answer::Holds(false));
    };
    Ok(Answer::Holds(
        definition::builtin_path(sema.db, ModuleDef::Adt(string)).as_deref()
            == Some("string::String"),
    ))
}
