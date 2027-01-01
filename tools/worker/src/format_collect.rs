//! Confirm that a mapped formatting macro resolves to standard `format!` and returns `String`.
use crate::{answer::node, macro_scope::written_macro};
use ra_ap_hir::Semantics;
use ra_ap_ide_db::RootDatabase;
use ra_ap_syntax::{AstNode, SourceFile, ast};
use whippy_evidence::{Answer, Reason, Span};

type Sema<'db> = Semantics<'db, RootDatabase>;

pub fn of(sema: &Sema<'_>, source: &SourceFile, span: Span) -> Result<Answer, Reason> {
    let call = node::<ast::MacroCall>(source, span).ok_or(Reason::NoNode)?;
    let item = written_macro(sema, &call).ok_or(Reason::Unresolved)?;
    let format = item.name(sema.db).as_str() == "format"
        && item.module(sema.db).krate(sema.db).is_builtin(sema.db)
        && !item.is_proc_macro();
    if !format {
        return Ok(Answer::Holds(false));
    }
    let collect = call
        .syntax()
        .ancestors()
        .filter_map(ast::MethodCallExpr::cast)
        .find(|method| {
            method
                .name_ref()
                .is_some_and(|name| name.text() == "collect")
        })
        .ok_or(Reason::NoNode)?;
    let result = sema
        .type_of_expr(&ast::Expr::MethodCallExpr(collect))
        .ok_or(Reason::UnknownType)?
        .original
        .strip_references();
    Ok(Answer::Holds(crate::iterator_maps::canonical_type(
        sema,
        &result,
        "string::String",
    )))
}
