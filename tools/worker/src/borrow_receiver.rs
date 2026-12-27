//! Built-in dereferencing at written method, field and callable-field receivers.
use ra_ap_hir::{Adjust, AutoBorrow, Semantics, Variant};
use ra_ap_ide_db::RootDatabase;
use ra_ap_syntax::{AstNode, SyntaxNode, ast};
use whippy_evidence::{Answer, Reason};

type Sema<'a> = Semantics<'a, RootDatabase>;

fn union_field(sema: &Sema<'_>, field: &ast::FieldExpr) -> Result<bool, Reason> {
    let resolved = sema.resolve_field(field).ok_or(Reason::Unresolved)?;
    Ok(resolved
        .left()
        .is_some_and(|member| matches!(member.parent_def(sema.db), Variant::Union(_))))
}

fn ordinary_operand(sema: &Sema<'_>, operand: &ast::Expr) -> Result<bool, Reason> {
    for node in operand.syntax().descendants() {
        if let Some(field) = ast::FieldExpr::cast(node.clone())
            && union_field(sema, &field)?
        {
            return Ok(false);
        }
        if let Some(prefix) = ast::PrefixExpr::cast(node)
            && prefix.op_kind() == Some(ast::UnaryOp::Deref)
        {
            let pointed = prefix.expr().ok_or(Reason::NoNode)?;
            let ty = sema
                .type_of_expr(&pointed)
                .ok_or(Reason::UnknownType)?
                .original;
            if !ty.is_reference() {
                return Ok(false);
            }
        }
    }
    Ok(true)
}

pub fn of(
    sema: &Sema<'_>,
    receiver: &ast::Expr,
    written: &ast::Expr,
    borrow: &ast::RefExpr,
    parent: &SyntaxNode,
) -> Result<Answer, Reason> {
    let operand = borrow.expr().ok_or(Reason::NoNode)?;
    if !ordinary_operand(sema, &operand)? {
        return Ok(Answer::Holds(false));
    }
    let adjustments = sema
        .expr_adjustments(receiver)
        .or_else(|| sema.expr_adjustments(written))
        .ok_or(Reason::UnknownType)?;
    let (derefs, reborrow) = match adjustments.split_last() {
        Some((last, before)) if matches!(last.kind, Adjust::Borrow(AutoBorrow::Ref(_))) => {
            (before, true)
        },
        Some(_) | None => (adjustments.as_slice(), false),
    };
    if derefs.is_empty()
        || !derefs
            .iter()
            .all(|step| step.source.is_reference() && matches!(step.kind, Adjust::Deref(None)))
    {
        return Ok(Answer::Holds(false));
    }

    if let Some(field) = ast::FieldExpr::cast(parent.clone()) {
        return Ok(Answer::Holds(!reborrow && !union_field(sema, &field)?));
    }
    if let Some(call) = ast::MethodCallExpr::cast(parent.clone()) {
        sema.resolve_method_call(&call).ok_or(Reason::Unresolved)?;
        // A final autoref can recreate the written borrow. Require an additional
        // deref so removing the borrow preserves the method lookup.
        return Ok(Answer::Holds(derefs.len() > usize::from(reborrow)));
    }
    if ast::CallExpr::can_cast(parent.kind()) {
        // Calling a field can borrow the dereferenced place for Fn or FnMut.
        return Ok(Answer::Holds(true));
    }
    Err(Reason::NoNode)
}
