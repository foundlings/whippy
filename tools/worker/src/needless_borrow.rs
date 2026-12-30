//! Built-in reference adjustments in reference contexts and receivers.
use ra_ap_hir::{Adjust, AutoBorrow, CallableKind, Semantics};
use ra_ap_ide_db::RootDatabase;
use ra_ap_syntax::{AstNode, SourceFile, SyntaxNode, ast};
use whippy_evidence::{Answer, Definition, Origin, Owner, Reason, Span};

use crate::answer::node;

#[derive(Clone, Copy)]
enum Position {
    Argument,
    TupleField(usize),
}

fn reference_parameter(
    sema: &Semantics<'_, RootDatabase>,
    argument: &SyntaxNode,
    position: Position,
) -> Option<bool> {
    let list = ast::ArgList::cast(argument.parent()?)?;
    let index = list.args().position(|arg| arg.syntax() == argument)?;
    let call = list.syntax().parent()?;
    let parameters = if let Some(call) = ast::CallExpr::cast(call.clone()) {
        let callable = sema.resolve_expr_as_callable(&call.expr()?)?;
        let CallableKind::Function(function) = callable.kind() else {
            return Some(false);
        };
        function.assoc_fn_params(sema.db)
    } else {
        let call = ast::MethodCallExpr::cast(call)?;
        sema.resolve_method_call(&call)?
            .params_without_self(sema.db)
    };
    // Use the declared type. A generic by-value parameter can be instantiated
    // with a reference without requiring the caller to pass a reference.
    let ty = parameters.get(index)?.ty();
    Some(match position {
        Position::Argument => ty.is_reference(),
        Position::TupleField(field) => ty
            .tuple_fields(sema.db)
            .get(field)
            .is_some_and(ra_ap_hir::Type::is_reference),
    })
}

// The adjustment belongs to one tuple field. Its siblings can require a
// different reference depth even when the written borrows look identical.
fn tuple_reference(
    sema: &Semantics<'_, RootDatabase>,
    tuple: &ast::TupleExpr,
    argument: &ast::Expr,
) -> Option<bool> {
    let parent = tuple.syntax().parent()?;
    let index = tuple.fields().position(|field| field == *argument)?;
    if let Some(binding) = ast::LetStmt::cast(parent.clone()) {
        let ast::Type::TupleType(ty) = binding.ty()? else {
            return Some(false);
        };
        return Some(matches!(ty.fields().nth(index)?, ast::Type::RefType(_)));
    }
    if reference_parameter(sema, tuple.syntax(), Position::TupleField(index))? {
        return Some(true);
    }
    // Option fixes the generic default type through its receiver.
    let args = ast::ArgList::cast(parent)?;
    let Some(method) = ast::MethodCallExpr::cast(args.syntax().parent()?) else {
        return Some(false);
    };
    if method.name_ref()?.text() != "unwrap_or" {
        return Some(false);
    }
    Some(matches!(crate::definition::method(sema, &method)?,
        Definition::Method { owner: Owner::Inherent { origin: Origin::Builtin, path }, name }
        if path == "option::Option" && name == "unwrap_or"))
}

// Removing a mutable borrow in an inferred match can move the binding.
// Require an independent reference expectation from the surrounding site.
fn expects_reference(sema: &Semantics<'_, RootDatabase>, argument: &ast::Expr) -> Option<bool> {
    if let Some(tuple) = ast::TupleExpr::cast(argument.syntax().parent()?) {
        return tuple_reference(sema, &tuple, argument);
    }
    let matched;
    let argument = if let Some(arm) = ast::MatchArm::cast(argument.syntax().parent()?) {
        let list = ast::MatchArmList::cast(arm.syntax().parent()?)?;
        matched = ast::Expr::MatchExpr(ast::MatchExpr::cast(list.syntax().parent()?)?);
        &matched
    } else {
        argument
    };
    if let Some(binding) = ast::LetStmt::cast(argument.syntax().parent()?) {
        return Some(matches!(binding.ty(), Some(ast::Type::RefType(_))));
    }
    reference_parameter(sema, argument.syntax(), Position::Argument)
}

pub fn of(
    sema: &Semantics<'_, RootDatabase>,
    source: &SourceFile,
    span: Span,
) -> Result<Answer, Reason> {
    if source
        .syntax()
        .token_at_offset(span.start.into())
        .right_biased()
        .is_some_and(|token| token.kind() == ra_ap_syntax::SyntaxKind::REF_KW)
    {
        return crate::borrow_pattern::of(sema, source, span);
    }
    let argument = node::<ast::Expr>(source, span).ok_or(Reason::NoNode)?;
    let mut written = argument.clone();
    while let ast::Expr::ParenExpr(paren) = written {
        written = paren.expr().ok_or(Reason::NoNode)?;
    }
    let ast::Expr::RefExpr(borrow) = &written else {
        return Err(Reason::NoNode);
    };
    if borrow.raw_token().is_some() {
        return Ok(Answer::Holds(false));
    }
    let parent = argument.syntax().parent().ok_or(Reason::NoNode)?;
    if borrow.mut_token().is_none()
        && (ast::MatchArm::can_cast(parent.kind())
            || ast::BreakExpr::can_cast(parent.kind())
            || ast::StmtList::can_cast(parent.kind()))
        && let Some(result) = crate::borrow_match::inferred(sema, &argument, borrow)?
    {
        return Ok(result);
    }
    if !ast::TupleExpr::can_cast(parent.kind())
        && !ast::ArgList::can_cast(parent.kind())
        && !ast::MatchArm::can_cast(parent.kind())
        && !ast::LetStmt::can_cast(parent.kind())
    {
        return crate::borrow_receiver::of(sema, &argument, &written, borrow, &parent);
    }
    let adjustments = sema
        .expr_adjustments(&argument)
        .or_else(|| sema.expr_adjustments(&written))
        .ok_or(Reason::UnknownType)?;
    let (derefs, reborrow) = match adjustments.split_last() {
        Some((last, before)) if matches!(last.kind, Adjust::Borrow(AutoBorrow::Ref(_))) => {
            (before, true)
        },
        Some(_) | None => (adjustments.as_slice(), false),
    };
    let reference_removed = derefs.len() > usize::from(reborrow)
        && derefs.iter().all(|adjustment| {
            adjustment.source.is_reference() && matches!(adjustment.kind, Adjust::Deref(None))
        })
        && adjustments
            .last()
            .is_some_and(|adjustment| adjustment.target.is_reference());
    if !reference_removed {
        return Ok(Answer::Holds(false));
    }
    expects_reference(sema, &argument)
        .map(Answer::Holds)
        .ok_or(Reason::Unresolved)
}
