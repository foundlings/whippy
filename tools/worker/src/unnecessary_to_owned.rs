use ra_ap_hir::{Adjust, AutoBorrow};
use ra_ap_syntax::{AstNode, SourceFile, ast};
use whippy_evidence::{Answer, Reason, Span};

use crate::{
    extraction::{self, Sema},
    implicit_clone::{Conversion, conversion},
};

pub fn of(sema: &Sema<'_>, source: &SourceFile, span: Span) -> Result<Answer, Reason> {
    let call = extraction::call(source, span)?;
    let function = sema.resolve_method_call(&call).ok_or(Reason::Unresolved)?;
    let Some(conversion) = conversion(sema, function) else {
        return Ok(Answer::Holds(false));
    };
    let Some(parent) = call
        .syntax()
        .ancestors()
        .skip(1)
        .find(|node| !ast::ParenExpr::can_cast(node.kind()))
    else {
        return Ok(Answer::Holds(false));
    };
    if let Some(split) = ast::MethodCallExpr::cast(parent.clone()) {
        return Ok(Answer::Holds(before_split(
            sema, &call, &split, conversion,
        )?));
    }
    let Some(borrow) = ast::RefExpr::cast(parent) else {
        return Ok(Answer::Holds(false));
    };
    if borrow.raw_token().is_some() || borrow.mut_token().is_some() {
        return Ok(Answer::Holds(false));
    }
    let receiver = call.receiver().ok_or(Reason::NoNode)?;
    let suffix_start = receiver.syntax().text_range().end();
    let receiver = sema.type_of_expr(&receiver).ok_or(Reason::UnknownType)?;
    let result = sema
        .type_of_expr(&ast::Expr::MethodCallExpr(call))
        .ok_or(Reason::UnknownType)?
        .original;
    let borrow = ast::Expr::RefExpr(borrow);
    let Some(adjustments) = sema.expr_adjustments(&borrow) else {
        return Ok(Answer::Holds(false));
    };
    let [first, rest @ ..] = adjustments.as_slice() else {
        return Ok(Answer::Holds(false));
    };
    if !matches!(first.kind, Adjust::Deref(None))
        || !rest
            .iter()
            .any(|adjustment| matches!(adjustment.kind, Adjust::Borrow(AutoBorrow::Ref(_))))
    {
        return Ok(Answer::Holds(false));
    }
    let target = &rest.last().ok_or(Reason::NoNode)?.target;
    if !target.is_reference() || target.is_mutable_reference() {
        return Ok(Answer::Holds(false));
    }
    let base = receiver.original.strip_references();
    let array = base.as_array(sema.db);
    if result == base && conversion != Conversion::Cow && array.is_none() {
        return Ok(Answer::Holds(false));
    }
    let wanted = target.strip_references();
    if let Some((element, _)) = array {
        return Ok(Answer::Holds(
            base.is_copy(sema.db) && wanted.as_slice() == Some(element),
        ));
    }
    if base == wanted {
        return Ok(Answer::Holds(true));
    }
    let method_receiver = receiver.adjusted.as_ref().unwrap_or(&receiver.original);
    if (conversion == Conversion::Cow || method_receiver.strip_references() == wanted)
        && base
            .autoderef(sema.db)
            .nth(1)
            .is_some_and(|ty| ty == wanted)
    {
        if receiver.original.is_reference() {
            return Ok(Answer::Holds(true));
        }
        return Ok(Answer::Spans(vec![Span {
            start: suffix_start.into(),
            end: span.end,
        }]));
    }
    Ok(Answer::Holds(false))
}

fn before_split(
    sema: &Sema<'_>,
    conversion_call: &ast::MethodCallExpr,
    split: &ast::MethodCallExpr,
    conversion: Conversion,
) -> Result<bool, Reason> {
    if !split.name_ref().is_some_and(|name| name.text() == "split") {
        return Ok(false);
    }
    let receiver = split.receiver().ok_or(Reason::NoNode)?;
    let receiver = crate::iterator_maps::bare(receiver)?;
    if receiver.syntax() != conversion_call.syntax() {
        return Ok(false);
    }

    let original = conversion_call.receiver().ok_or(Reason::NoNode)?;
    let original = sema
        .type_of_expr(&original)
        .ok_or(Reason::UnknownType)?
        .original;
    let original = original.strip_references();
    let function = sema.resolve_method_call(split).ok_or(Reason::Unresolved)?;
    let Some(owner) = crate::string_facts::inherent_type(sema.db, function) else {
        return Ok(false);
    };
    Ok((original.is_str()
        && owner.is_str()
        && matches!(conversion, Conversion::Owned | Conversion::String))
        || (original.is_array()
            && owner.is_slice()
            && matches!(conversion, Conversion::Owned | Conversion::Vector)))
}
