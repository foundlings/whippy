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
    Some(match ungroup(expression)? {
        ast::Expr::PathExpr(path) => matches!(
            sema.resolve_path(&path.path()?)?,
            PathResolution::Def(
                ModuleDef::Const(_) | ModuleDef::Adt(_) | ModuleDef::EnumVariant(_)
            )
        ),
        ast::Expr::Literal(_) => true,
        ast::Expr::FieldExpr(field) => constant_expression(sema, field.expr()?)?,
        ast::Expr::RefExpr(reference) if reference.mut_token().is_none() => {
            constant_expression(sema, reference.expr()?)?
        },
        ast::Expr::CallExpr(call) => {
            let ast::Expr::PathExpr(path) = call.expr()? else {
                return Some(false);
            };
            matches!(
                sema.resolve_path(&path.path()?)?,
                PathResolution::Def(ModuleDef::Adt(_) | ModuleDef::EnumVariant(_))
            ) && call
                .arg_list()?
                .args()
                .all(|argument| constant_expression(sema, argument) == Some(true))
        },
        _ => false,
    })
}

fn stable_receiver(sema: &Sema<'_>, receiver: ast::Expr) -> Option<bool> {
    let receiver = ungroup(receiver)?;
    match &receiver {
        ast::Expr::PathExpr(path)
            if let PathResolution::Local(local) = sema.resolve_path(&path.path()?)? =>
        {
            Some(!local.is_mut(sema.db))
        },
        ast::Expr::FieldExpr(field) => stable_receiver(sema, field.expr()?),
        _ => constant_expression(sema, receiver),
    }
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
