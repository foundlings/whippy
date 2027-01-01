use crate::{answer::node, extraction::Sema};
use ra_ap_hir::ModuleDef;
use ra_ap_syntax::{AstNode, SourceFile, ast};
use whippy_evidence::{Answer, Reason, ReturnContainer, Span};

pub fn of(sema: &Sema<'_>, source: &SourceFile, span: Span) -> Result<Answer, Reason> {
    let expression = node::<ast::Expr>(source, span).ok_or(Reason::NoNode)?;
    let found = match &expression {
        ast::Expr::MethodCallExpr(call) => {
            if !matches!(call.name_ref().as_ref().map(|name| name.text()).as_deref(), Some("unwrap" | "expect")) {
                return Ok(Answer::UnwrapInResult(None));
            }
            let Some(whippy_evidence::Definition::Method {
                owner: whippy_evidence::Owner::Inherent {
                    origin: whippy_evidence::Origin::Builtin,
                    path,
                },
                ..
            }) = crate::definition::method(sema, call) else {
                return Ok(Answer::UnwrapInResult(None));
            };
            container(&path)
        },
        ast::Expr::CallExpr(call) => {
            let Some(path) = call.expr()
                .and_then(|callee| ast::PathExpr::cast(callee.syntax().clone()))
                .and_then(|callee| callee.path()) else {
                return Ok(Answer::UnwrapInResult(None));
            };
            let name = path.segment().and_then(|segment| segment.name_ref()).map(|name| name.text());
            if !matches!(name.as_deref(), Some("unwrap" | "expect")) {
                return Ok(Answer::UnwrapInResult(None));
            }
            let Some(whippy_evidence::Definition::Method {
                owner: whippy_evidence::Owner::Inherent {
                    origin: whippy_evidence::Origin::Builtin,
                    path: owner,
                },
                ..
            }) = crate::definition::call(sema, call) else {
                return Ok(Answer::UnwrapInResult(None));
            };
            container(&owner)
        },
        _ => return Err(Reason::NoNode),
    };
    let Some(container) = found else {
        return Ok(Answer::UnwrapInResult(None));
    };
    let mut function = None;
    for ancestor in expression.syntax().ancestors().skip(1) {
        if ast::ClosureExpr::can_cast(ancestor.kind())
            || ast::Const::can_cast(ancestor.kind())
            || ast::Static::can_cast(ancestor.kind())
        {
            return Ok(Answer::UnwrapInResult(None));
        }
        if let Some(candidate) = ast::Fn::cast(ancestor) {
            function = Some(candidate);
            break;
        }
    }
    let Some(function) = function else {
        return Ok(Answer::UnwrapInResult(None));
    };
    let Some(return_type) = function.ret_type().and_then(|ret| ret.ty()) else {
        return Ok(Answer::UnwrapInResult(None));
    };
    let return_type = sema.resolve_type(&return_type).ok_or(Reason::UnknownType)?;
    let Some(adt) = return_type.as_adt() else {
        return Ok(Answer::UnwrapInResult(None));
    };
    let Some(path) = crate::definition::builtin_path(sema.db, ModuleDef::Adt(adt)) else {
        return Ok(Answer::UnwrapInResult(None));
    };
    let returned = container(&path);
    Ok(Answer::UnwrapInResult((returned == Some(container)).then_some(container)))
}

fn container(path: &str) -> Option<ReturnContainer> {
    match path {
        "option::Option" => Some(ReturnContainer::Option),
        "result::Result" => Some(ReturnContainer::Result),
        _ => None,
    }
}
