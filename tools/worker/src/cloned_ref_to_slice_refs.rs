use ra_ap_hir::{ModuleDef, PathResolution};
use ra_ap_syntax::{
    AstNode, SourceFile,
    ast::{self, HasArgList},
};
use whippy_evidence::{Answer, Reason, Span};

use crate::{
    definition,
    extraction::{self, Sema, ungroup},
    implicit_clone::{Conversion, conversion},
};

fn constant_expression(sema: &Sema<'_>, expression: ast::Expr) -> Option<bool> {
    let expression = ungroup(expression)?;
    if let ast::Expr::PathExpr(path) = expression {
        return Some(matches!(
            sema.resolve_path(&path.path()?)?,
            PathResolution::Def(
                ModuleDef::Const(_) | ModuleDef::Adt(_) | ModuleDef::EnumVariant(_)
            )
        ));
    }
    if let ast::Expr::FieldExpr(field) = expression {
        return constant_expression(sema, field.expr()?);
    }
    if let ast::Expr::RefExpr(reference) = &expression
        && reference.mut_token().is_none()
    {
        return constant_expression(sema, reference.expr()?);
    }
    if let ast::Expr::CallExpr(call) = expression {
        let ast::Expr::PathExpr(path) = call.expr()? else {
            return Some(false);
        };
        return Some(
            matches!(
                sema.resolve_path(&path.path()?)?,
                PathResolution::Def(ModuleDef::Adt(_) | ModuleDef::EnumVariant(_))
            ) && call
                .arg_list()?
                .args()
                .all(|argument| constant_expression(sema, argument) == Some(true)),
        );
    }
    Some(matches!(expression, ast::Expr::Literal(_)))
}

fn stable_receiver(sema: &Sema<'_>, receiver: ast::Expr) -> Option<bool> {
    let receiver = ungroup(receiver)?;
    if let ast::Expr::PathExpr(path) = &receiver
        && let PathResolution::Local(local) = sema.resolve_path(&path.path()?)?
    {
        return Some(!local.is_mut(sema.db));
    }
    if let ast::Expr::FieldExpr(field) = receiver {
        return stable_receiver(sema, field.expr()?);
    }
    constant_expression(sema, receiver)
}

pub fn of(sema: &Sema<'_>, source: &SourceFile, span: Span) -> Result<Answer, Reason> {
    let call = extraction::call(source, span)?;
    let function = sema.resolve_method_call(&call).ok_or(Reason::Unresolved)?;
    let conversion = conversion(sema, function);
    let clone = definition::builtin_trait_method(sema.db, function, "clone::Clone");
    if !clone
        && !matches!(
            conversion,
            Some(
                Conversion::Owned
                    | Conversion::String
                    | Conversion::Vector
                    | Conversion::Path
                    | Conversion::OsString
            )
        )
    {
        return Ok(Answer::Holds(false));
    }
    let receiver = call.receiver().ok_or(Reason::NoNode)?;
    if stable_receiver(sema, receiver.clone()) != Some(true) {
        return Ok(Answer::Holds(false));
    }
    let actual = sema.type_of_expr(&receiver).ok_or(Reason::UnknownType)?;
    let output = sema
        .type_of_expr(&ast::Expr::MethodCallExpr(call.clone()))
        .ok_or(Reason::UnknownType)?
        .original;
    let available = actual.adjusted.as_ref().unwrap_or(&actual.original);
    if !available.is_reference() || available.is_mutable_reference() {
        return Ok(Answer::Holds(false));
    }
    let const_context = call.syntax().ancestors().any(|node| {
        ast::Const::can_cast(node.kind())
            || ast::Static::can_cast(node.kind())
            || ast::Fn::cast(node).is_some_and(|function| function.const_token().is_some())
    });
    let minimum = if const_context {
        (1, 63, 0)
    } else {
        (1, 28, 0)
    };
    let output_matches = available
        .as_reference_inner()
        .is_some_and(|borrowed| borrowed == output)
        || matches!(conversion, Some(Conversion::Path | Conversion::OsString))
            && actual.original.autoderef(sema.db).any(|ty| ty == output);
    Ok(Answer::Holds(
        output_matches && crate::written_msrv::supports(call.syntax(), minimum)?,
    ))
}
