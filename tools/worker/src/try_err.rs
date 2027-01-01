use crate::{definition, extraction::Sema};
use ra_ap_hir::{ModuleDef, Type};
use ra_ap_syntax::{AstNode, SourceFile, ast};
use whippy_evidence::{Answer, ErrorReturn, ErrorShape, Origin, Reason, Span};

fn builtin_path(sema: &Sema<'_>, ty: &Type<'_>) -> Option<String> {
    let adt = ty.as_adt()?;
    let krate = adt.module(sema.db).krate(sema.db);
    krate.is_builtin(sema.db).then(|| ModuleDef::Adt(adt).canonical_path(sema.db, krate.edition(sema.db))).flatten()
}

fn result_error(sema: &Sema<'_>, ty: &Type<'_>) -> Option<Type<'_>> {
    (builtin_path(sema, ty)?.as_str() == "result::Result")
        .then(|| ty.type_arguments().nth(1))
        .flatten()
}

pub fn of(sema: &Sema<'_>, source: &SourceFile, span: Span) -> Result<Answer, Reason> {
    let expression = crate::answer::node::<ast::TryExpr>(source, span).ok_or(Reason::NoNode)?;
    let operand = expression.expr().ok_or(Reason::NoNode)?;
    let ast::Expr::CallExpr(call) = operand else {
        return Ok(Answer::TryErr(None));
    };
    let Some(whippy_evidence::Definition::Method {
        owner: whippy_evidence::Owner::Inherent { origin: Origin::Builtin, path },
        name,
    }) = definition::call(sema, &call) else {
        return Ok(Answer::TryErr(None));
    };
    if path != "result::Result" || name != "Err" {
        return Ok(Answer::TryErr(None));
    }
    let argument = call.arg_list().and_then(|args| args.args().next()).ok_or(Reason::NoNode)?;
    let error_type = sema.type_of_expr(&argument).ok_or(Reason::UnknownType)?.original;
    let mut destination = None;
    for ancestor in expression.syntax().ancestors() {
        if let Some(closure) = ast::ClosureExpr::cast(ancestor.clone()) {
            destination = sema.resolve_expr_as_callable(&ast::Expr::ClosureExpr(closure)).map(|callable| callable.return_type(sema.db));
            break;
        }
        if let Some(function) = ast::Fn::cast(ancestor.clone()) {
            destination = function.ret_type().and_then(|ty| sema.resolve_type(&ty));
            break;
        }
    }
    let Some(destination) = destination else {
        return Ok(Answer::TryErr(None));
    };
    let (shape, convert) = if let Some(error) = result_error(sema, &destination) {
        (ErrorShape::Result, error_type != error)
    } else if builtin_path(sema, &destination).as_deref() == Some("task::Poll") {
        let ready = destination.type_arguments().next().ok_or(Reason::UnknownType)?;
        let (shape, error) = if let Some(error) = result_error(sema, &ready) {
            (ErrorShape::Poll, error)
        } else if builtin_path(sema, &ready).as_deref() == Some("option::Option") {
            let result = ready.type_arguments().next().ok_or(Reason::UnknownType)?;
            (ErrorShape::PollOption, result_error(sema, &result).ok_or(Reason::UnknownType)?)
        } else {
            return Ok(Answer::TryErr(None));
        };
        return Ok(Answer::TryErr(Some(ErrorReturn { shape, convert: error_type != error })));
    } else {
        return Ok(Answer::TryErr(None));
    };
    Ok(Answer::TryErr(Some(ErrorReturn { shape, convert })))
}
