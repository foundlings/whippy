use ra_ap_hir::{Function, ModuleDef, PathResolution, Semantics};
use ra_ap_ide_db::RootDatabase;
use ra_ap_syntax::{SourceFile, ast, ast::HasArgList};
use whippy_evidence::{Answer, Reason, Span};

use crate::{answer::node, definition};

fn standard_box_new(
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
            == Some("boxed::Box::new"))
    .then_some(function)
}

pub fn of(
    sema: &Semantics<'_, RootDatabase>,
    source: &SourceFile,
    span: Span,
) -> Result<Answer, Reason> {
    let call = node::<ast::CallExpr>(source, span).ok_or(Reason::NoNode)?;
    if standard_box_new(sema, &call).is_none() {
        return Ok(Answer::Holds(false));
    }
    let info = sema.type_of_expr(&call).ok_or(Reason::UnknownType)?;
    let borrowed_box = info.adjusted().as_reference().is_some_and(|(inner, _)| {
        inner.as_adt().is_some_and(|adt| {
            definition::builtin_path(sema.db, ModuleDef::Adt(adt)).as_deref()
                == Some("boxed::Box")
        })
    });
    Ok(Answer::Holds(
        info.adjusted().as_reference().is_some() && !borrowed_box,
    ))
}
