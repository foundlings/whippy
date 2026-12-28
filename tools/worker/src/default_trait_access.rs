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

fn immediately_reassigned(call: &ast::CallExpr) -> bool {
    let statement = call
        .syntax()
        .ancestors()
        .skip(1)
        .find(|parent| !ast::ParenExpr::can_cast(parent.kind()))
        .and_then(ast::LetStmt::cast);
    let Some(statement) = statement else {
        return false;
    };
    let Some(ast::Pat::IdentPat(binding)) = statement.pat() else {
        return false;
    };
    let Some(name) = binding.name() else {
        return false;
    };
    let Some(assignment) = statement
        .syntax()
        .next_sibling()
        .and_then(ast::ExprStmt::cast)
        .and_then(|statement| statement.expr())
    else {
        return false;
    };
    let ast::Expr::BinExpr(assignment) = assignment else {
        return false;
    };
    if assignment.op_kind() != Some(ast::BinaryOp::Assignment { op: None }) {
        return false;
    }
    let Some(ast::Expr::FieldExpr(field)) = assignment.lhs() else {
        return false;
    };
    let Some(ast::Expr::PathExpr(base)) = field.expr() else {
        return false;
    };
    base.path()
        .and_then(|path| path.as_single_name_ref())
        .is_some_and(|base| base.text() == name.text())
}

pub fn of(sema: &Sema<'_>, source: &SourceFile, span: Span) -> Result<Answer, Reason> {
    let call = crate::answer::node::<ast::CallExpr>(source, span).ok_or(Reason::NoNode)?;
    let ast::Expr::PathExpr(callee) = call.expr().and_then(ungroup).ok_or(Reason::NoNode)? else {
        return Ok(Answer::Holds(false));
    };
    let path = callee.path().ok_or(Reason::NoNode)?;
    let qualifier = path.qualifier().ok_or(Reason::NoNode)?;
    if !matches!(
        sema.resolve_path(&qualifier),
        Some(PathResolution::Def(ModuleDef::Trait(_)))
    ) || immediately_reassigned(&call)
    {
        return Ok(Answer::Holds(false));
    }
    let resolution = sema.resolve_path(&path).ok_or(Reason::Unresolved)?;
    let PathResolution::Def(ModuleDef::Function(function)) = resolution else {
        return Ok(Answer::Holds(false));
    };
    let output = sema
        .type_of_expr(&ast::Expr::CallExpr(call))
        .ok_or(Reason::UnknownType)?
        .original;
    Ok(Answer::Holds(
        definition::builtin_trait_method(sema.db, function, "default::Default")
            && output.as_adt().is_some(),
    ))
}
