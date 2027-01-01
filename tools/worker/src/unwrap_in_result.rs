use crate::{
    answer::node,
    extraction::{self, Container, Sema},
};
use ra_ap_syntax::{AstNode, SourceFile, ast};
use whippy_evidence::{Answer, Reason, ReturnContainer, Span, Definition, Owner, Origin};

pub fn of(sema: &Sema<'_>, source: &SourceFile, span: Span) -> Result<Answer, Reason> {
    let expr = node::<ast::Expr>(source, span).ok_or(Reason::NoNode)?;
    let found = match &expr {
        ast::Expr::MethodCallExpr(call) => extraction::container(sema, call),
        ast::Expr::CallExpr(call) => match crate::definition::call(sema, call) {
            Some(Definition::Method {
                owner:
                    Owner::Inherent {
                        origin: Origin::Builtin,
                        path,
                    },
                ..
            }) => Container::for_path(&path),
            _ => None,
        },
        _ => return Err(Reason::NoNode),
    };
    let Some(found) = found else {
        return Ok(Answer::UnwrapInResult(None));
    };
    for ancestor in expr.syntax().ancestors().skip(1) {
        if ast::ClosureExpr::can_cast(ancestor.kind())
            || ast::Const::can_cast(ancestor.kind())
            || ast::Static::can_cast(ancestor.kind())
            || ast::BlockExpr::cast(ancestor.clone())
                .is_some_and(|b| b.async_token().is_some() || b.const_token().is_some())
        {
            break;
        }
        if let Some(f) = ast::Fn::cast(ancestor) {
            let Some(ty) = f.ret_type().and_then(|ret| ret.ty()) else {
                break;
            };
            let ret = sema.resolve_type(&ty).ok_or(Reason::UnknownType)?;
            if extraction::typed_container(sema, &ret) == Some(found) {
                return Ok(Answer::UnwrapInResult(Some(match found {
                    Container::Result => ReturnContainer::Result,
                    Container::Option => ReturnContainer::Option,
                })));
            }
            break;
        }
    }
    Ok(Answer::UnwrapInResult(None))
}
