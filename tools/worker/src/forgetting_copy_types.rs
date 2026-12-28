use ra_ap_hir::{Function, ModuleDef, PathResolution, Semantics};
use ra_ap_ide_db::RootDatabase;
use ra_ap_syntax::{SourceFile, ast, ast::HasArgList};
use whippy_evidence::{Answer, Reason, Span};

use crate::answer::node;

fn standard_forget(
    sema: &Semantics<'_, RootDatabase>,
    call: &ast::CallExpr,
) -> Option<Function> {
    let ast::Expr::PathExpr(callee) = call.expr()? else {
        return None;
    };
    let PathResolution::Def(ModuleDef::Function(function)) = sema.resolve_path(&callee.path()?)?
    else {
        return None;
    };
    let db = sema.db;
    let krate = function.module(db).krate(db);
    (krate.is_builtin(db)
        && ModuleDef::Function(function)
            .canonical_path(db, krate.edition(db))
            .as_deref()
            == Some("mem::forget"))
    .then_some(function)
}

pub fn of(
    sema: &Semantics<'_, RootDatabase>,
    source: &SourceFile,
    span: Span,
) -> Result<Answer, Reason> {
    let call = node::<ast::CallExpr>(source, span).ok_or(Reason::NoNode)?;
    if standard_forget(sema, &call).is_none() {
        return Ok(Answer::Holds(false));
    }
    let value = call
        .arg_list()
        .and_then(|arguments| arguments.args().next())
        .ok_or(Reason::NoNode)?;
    let info = sema.type_of_expr(&value).ok_or(Reason::UnknownType)?;
    Ok(Answer::Holds(
        !info.original.is_reference() && info.original.is_copy(sema.db),
    ))
}
