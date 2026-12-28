use ra_ap_hir::{ModuleDef, PathResolution};
use ra_ap_syntax::{
    AstNode, SourceFile,
    ast::{self, HasName},
};
use whippy_evidence::{Answer, Reason, Span};

use crate::{
    definition,
    extraction::{Sema, ungroup},
};

fn is_standard_default(sema: &Sema<'_>, call: &ast::CallExpr) -> Result<bool, Reason> {
    let ast::Expr::PathExpr(callee) = call.expr().and_then(ungroup).ok_or(Reason::NoNode)? else {
        return Ok(false);
    };
    let path = callee.path().ok_or(Reason::NoNode)?;
    let Some(qualifier) = path.qualifier() else {
        return Ok(false);
    };
    if !matches!(
        sema.resolve_path(&qualifier),
        Some(PathResolution::Def(ModuleDef::Trait(_)))
    ) {
        return Ok(false);
    }
    let resolution = sema.resolve_path(&path).ok_or(Reason::Unresolved)?;
    let PathResolution::Def(ModuleDef::Function(function)) = resolution else {
        return Ok(false);
    };
    let output = sema
        .type_of_expr(&ast::Expr::CallExpr(call))
        .ok_or(Reason::UnknownType)?
        .original;
    Ok(
        definition::builtin_trait_method(sema.db, function, "default::Default")
            && output.as_adt().is_some(),
    )
}

pub fn of(sema: &Sema<'_>, source: &SourceFile, span: Span) -> Result<Answer, Reason> {
    let call = crate::answer::node::<ast::CallExpr>(source, span).ok_or(Reason::NoNode)?;
    Ok(Answer::Holds(is_standard_default(sema, &call)?))
}
