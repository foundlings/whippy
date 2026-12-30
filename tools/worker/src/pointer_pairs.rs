//! Type and visibility checks for raw-pointer and reference transmutes.
use crate::{
    extraction::Sema,
    pointers::{has_lifetime, is_bytes_to_string, standard_transmute},
};
use ra_ap_hir::{Adt, HasVisibility, Type};
use ra_ap_syntax::{AstNode, ast};
use whippy_evidence::Reason;

fn types<'db>(
    sema: &Sema<'db>,
    call: &ast::CallExpr,
) -> Result<Option<(Type<'db>, Type<'db>)>, Reason> {
    let Some((argument, output)) = standard_transmute(sema, call)? else {
        return Ok(None);
    };
    let input = sema
        .type_of_expr(&argument)
        .ok_or(Reason::UnknownType)?
        .adjusted();
    if input.contains_unknown() {
        return Err(Reason::UnknownType);
    }
    Ok(Some((input, output)))
}

pub(crate) fn raw(sema: &Sema<'_>, call: &ast::CallExpr) -> Result<bool, Reason> {
    let Some((input, output)) = types(sema, call)? else {
        return Ok(false);
    };
    if !output.is_raw_ptr() || input == output && !has_lifetime(sema.db, &input, &mut 64)? {
        return Ok(false);
    }
    if input.is_raw_ptr() {
        return Ok(true);
    }
    Ok(visible_pointer(sema, call, &input)?.is_some())
}

pub(crate) fn visible_pointer<'db>(
    sema: &Sema<'db>,
    call: &ast::CallExpr,
    input: &Type<'db>,
) -> Result<Option<(ra_ap_hir::Field, Type<'db>)>, Reason> {
    if !matches!(input.as_adt(), Some(Adt::Struct(_))) {
        return Ok(None);
    }
    let fields = input.fields(sema.db);
    let Ok([(field, ty)]) = <[_; 1]>::try_from(fields) else {
        return Ok(None);
    };
    let scope = sema.scope(call.syntax()).ok_or(Reason::NoNode)?;
    Ok((ty.is_raw_ptr() && field.is_visible_from(sema.db, scope.module())).then_some((field, ty)))
}

fn const_context(call: &ast::CallExpr) -> bool {
    for node in call.syntax().ancestors().skip(1) {
        if let Some(function) = ast::Fn::cast(node.clone()) {
            return function.const_token().is_some();
        }
        if ast::ClosureExpr::can_cast(node.kind()) {
            return false;
        }
        if ast::Const::can_cast(node.kind())
            || ast::Static::can_cast(node.kind())
            || ast::Variant::can_cast(node.kind())
            || ast::BlockExpr::cast(node).is_some_and(|block| block.const_token().is_some())
        {
            return true;
        }
    }
    false
}

pub(crate) fn reference(sema: &Sema<'_>, call: &ast::CallExpr) -> Result<bool, Reason> {
    if const_context(call) {
        return Ok(false);
    }
    let Some((input, output)) = types(sema, call)? else {
        return Ok(false);
    };
    let Some((from, to)) = input.as_reference().zip(output.as_reference()) else {
        return Ok(false);
    };
    Ok(from != to && !is_bytes_to_string(&input, &output))
}
