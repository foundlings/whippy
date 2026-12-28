//! Resolve a direct libc strlen call and its standard C string receiver.
use ra_ap_hir::{ModuleDef, PathResolution, Semantics, Type};
use ra_ap_ide_db::RootDatabase;
use ra_ap_syntax::{AstNode, SourceFile, ast};
use whippy_evidence::{Answer, Reason, Span};

type Semantic<'db> = Semantics<'db, RootDatabase>;

pub fn of(sema: &Semantic<'_>, source: &SourceFile, span: Span) -> Result<Answer, Reason> {
    let call = crate::answer::node::<ast::CallExpr>(source, span).ok_or(Reason::NoNode)?;
    let Some(ast::Expr::PathExpr(path)) = call.expr() else {
        return Ok(Answer::Holds(false));
    };
    let Some(PathResolution::Def(ModuleDef::Function(function))) =
        path.path().and_then(|path| sema.resolve_path(&path))
    else {
        return Ok(Answer::Holds(false));
    };
    if function.name(sema.db).as_str() != "strlen"
        || !function
            .module(sema.db)
            .krate(sema.db)
            .display_name(sema.db)
            .is_some_and(|name| name.canonical_name().as_str() == "libc")
    {
        return Ok(Answer::Holds(false));
    }
    let arguments = call.arg_list().ok_or(Reason::NoNode)?;
    let mut arguments = arguments.args();
    let Some(argument) = arguments.next() else {
        return Ok(Answer::Holds(false));
    };
    if arguments.next().is_some() {
        return Ok(Answer::Holds(false));
    }
    let ast::Expr::MethodCallExpr(pointer) = argument else {
        return Ok(Answer::Holds(false));
    };
    if !pointer.name_ref().is_some_and(|name| name.text() == "as_ptr") {
        return Ok(Answer::Holds(false));
    }
    let receiver = pointer.receiver().ok_or(Reason::NoNode)?;
    let info = sema.type_of_expr(&receiver).ok_or(Reason::UnknownType)?;
    Ok(Answer::Holds(standard_c_string(
        sema,
        info.original.strip_references(),
    )))
}

fn standard_c_string(sema: &Semantic<'_>, ty: Type<'_>) -> bool {
    let Some(adt) = ty.as_adt() else {
        return false;
    };
    let krate = adt.module(sema.db).krate(sema.db);
    if !krate.is_builtin(sema.db) {
        return false;
    }
    ModuleDef::Adt(adt)
        .canonical_path(sema.db, krate.edition(sema.db))
        .is_some_and(|path| {
            matches!(
                path.as_str(),
                "core::ffi::c_str::CStr" | "alloc::ffi::c_str::CString"
            )
        })
}
