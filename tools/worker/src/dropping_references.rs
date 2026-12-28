use ra_ap_hir::{Function, ModuleDef, PathResolution, Semantics};
use ra_ap_ide_db::RootDatabase;
use ra_ap_syntax::{SourceFile, ast, ast::HasArgList};
use whippy_evidence::{Answer, Reason, Span};

use crate::answer::node;

fn standard_call(
    sema: &Semantics<'_, RootDatabase>,
    call: &ast::CallExpr,
    path: &str,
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
            == Some(path))
    .then_some(function)
}

pub fn of(
    sema: &Semantics<'_, RootDatabase>,
    source: &SourceFile,
    span: Span,
) -> Result<Answer, Reason> {
    let call = node::<ast::CallExpr>(source, span).ok_or(Reason::NoNode)?;
    let path = ["mem::drop", "ptr::drop_in_place"]
        .into_iter()
        .find(|path| standard_call(sema, &call, path).is_some());
    let Some(path) = path else {
        return Ok(Answer::Holds(false));
    };
    let value = call
        .arg_list()
        .and_then(|arguments| arguments.args().next())
        .ok_or(Reason::NoNode)?;
    let info = sema.type_of_expr(&value).ok_or(Reason::UnknownType)?;
    let reference = match path {
        "mem::drop" => info.original.is_reference(),
        "ptr::drop_in_place" => info
            .original
            .as_raw_ptr()
            .is_some_and(|(inner, _)| inner.is_reference()),
        _ => false,
    };
    Ok(Answer::Holds(reference))
}
