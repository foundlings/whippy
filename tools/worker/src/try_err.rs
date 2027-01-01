use crate::{definition, extraction::Sema};
use ra_ap_hir::{ModuleDef, Type};
use ra_ap_syntax::{AstNode, SourceFile, ast, ast::HasArgList};
use whippy_evidence::{Answer, ErrorReturn, ErrorShape, Reason, Span};

fn builtin_path(sema: &Sema<'_>, ty: &Type<'_>) -> Option<String> {
    let adt = ty.as_adt()?;
    let krate = adt.module(sema.db).krate(sema.db);
    krate
        .is_builtin(sema.db)
        .then(|| ModuleDef::Adt(adt).canonical_path(sema.db, krate.edition(sema.db)))
        .flatten()
}

fn result_error<'db>(sema: &Sema<'db>, ty: &Type<'db>) -> Option<Type<'db>> {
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
    let Some(ast::Expr::PathExpr(path)) = call.expr() else {
        return Ok(Answer::TryErr(None));
    };
    let ra_ap_hir::PathResolution::Def(ModuleDef::EnumVariant(v)) = sema
        .resolve_path(&path.path().ok_or(Reason::NoNode)?)
        .ok_or(Reason::Unresolved)?
    else {
        return Ok(Answer::TryErr(None));
    };
    if v.name(sema.db).as_str() != "Err"
        || definition::builtin_path(
            sema.db,
            ModuleDef::Adt(ra_ap_hir::Adt::Enum(v.parent_enum(sema.db))),
        )
        .as_deref()
            != Some("result::Result")
    {
        return Ok(Answer::TryErr(None));
    }
    let argument = call
        .arg_list()
        .and_then(|args| args.args().next())
        .ok_or(Reason::NoNode)?;
    let error_type = sema
        .type_of_expr(&argument)
        .ok_or(Reason::UnknownType)?
        .original;
    let mut destination = None;
    for ancestor in expression.syntax().ancestors() {
        if ast::BlockExpr::cast(ancestor.clone())
            .is_some_and(|b| b.try_block_modifier().is_some() || b.async_token().is_some())
        {
            return Ok(Answer::TryErr(None));
        }
        if let Some(closure) = ast::ClosureExpr::cast(ancestor.clone()) {
            destination = closure
                .body()
                .and_then(|body| sema.type_of_expr(&body))
                .map(|info| info.adjusted());
            break;
        }
        if let Some(function) = ast::Fn::cast(ancestor.clone()) {
            destination = function
                .ret_type()
                .and_then(|ret| ret.ty())
                .and_then(|ty| sema.resolve_type(&ty));
            break;
        }
    }
    let Some(destination) = destination else {
        return Ok(Answer::TryErr(None));
    };
    let (shape, error) = if let Some(error) = result_error(sema, &destination) {
        (ErrorShape::Result, error)
    } else if builtin_path(sema, &destination).as_deref() == Some("task::poll::Poll") {
        let ready = destination
            .type_arguments()
            .next()
            .ok_or(Reason::UnknownType)?;
        if let Some(error) = result_error(sema, &ready) {
            (ErrorShape::Poll, error)
        } else if builtin_path(sema, &ready).as_deref() == Some("option::Option") {
            let result = ready.type_arguments().next().ok_or(Reason::UnknownType)?;
            (
                ErrorShape::PollOption,
                result_error(sema, &result).ok_or(Reason::UnknownType)?,
            )
        } else {
            return Ok(Answer::TryErr(None));
        }
    } else {
        return Ok(Answer::TryErr(None));
    };
    if error.contains_unknown() || error_type.contains_unknown() {
        return Err(Reason::UnknownType);
    }
    Ok(Answer::TryErr(Some(ErrorReturn {
        shape,
        convert: error != error_type,
    })))
}
