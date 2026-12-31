//! Resolve both operands before proposing a slice byte count.
use crate::{
    answer::node,
    constant::initializer,
    definition::builtin_path,
    float_accuracy::standard_library,
    iterator_maps::{Sema, resolved_type},
};
use ra_ap_hir::{ModuleDef, PathResolution};
use ra_ap_syntax::{
    SourceFile, AstNode,
    ast::{self, Expr, HasArgList, HasGenericArgs},
};
use whippy_evidence::{Reason, SliceBytes, SliceLibrary, Span};

fn operand(sema: &Sema<'_>, mut expr: Expr) -> Option<Expr> {
    for _ in 0u8..16 {
        let Expr::PathExpr(path) = expr else {
            return Some(expr);
        };
        let PathResolution::Local(local) = sema.resolve_path(&path.path()?)? else {
            return None;
        };
        if local.primary_source(sema.db).source.file_id.is_macro() {
            return None;
        }
        expr = initializer(sema, local)?;
    }
    None
}

pub(crate) fn of(
    sema: &Sema<'_>,
    source: &SourceFile,
    span: Span,
) -> Result<Option<SliceBytes>, Reason> {
    let product = node::<ast::BinExpr>(source, span).ok_or(Reason::NoNode)?;
    let (len, size) = match (
        product.lhs().and_then(|e| operand(sema, e)),
        product.rhs().and_then(|e| operand(sema, e)),
    ) {
        (Some(Expr::MethodCallExpr(len)), Some(Expr::CallExpr(size)))
        | (Some(Expr::CallExpr(size)), Some(Expr::MethodCallExpr(len))) => (len, size),
        _ => return Ok(None),
    };
    if len.name_ref().is_none_or(|name| name.text() != "len")
        || len
            .arg_list()
            .is_none_or(|args| args.args().next().is_some())
        || size
            .arg_list()
            .is_none_or(|args| args.args().next().is_some())
    {
        return Ok(None);
    }
    let Some(Expr::PathExpr(path)) = size.expr() else {
        return Ok(None);
    };
    let path = path.path().ok_or(Reason::NoNode)?;
    let PathResolution::Def(def @ ModuleDef::Function(_)) =
        sema.resolve_path(&path).ok_or(Reason::Unresolved)?
    else {
        return Ok(None);
    };
    if builtin_path(sema.db, def).as_deref() != Some("mem::size_of") {
        return Ok(None);
    }
    let Some(ast::GenericArg::TypeArg(arg)) = path
        .segment()
        .and_then(|s| s.generic_arg_list()?.generic_args().next())
    else {
        return Ok(None);
    };
    let element = sema
        .resolve_type(&arg.ty().ok_or(Reason::NoNode)?)
        .ok_or(Reason::UnknownType)?;
    let receiver = len.receiver().ok_or(Reason::NoNode)?;
    if matches!(receiver, Expr::MacroExpr(_)) {
        return Ok(None);
    }
    // Moving a saved length to the product must not repeat a call or
    // refer to a different binding introduced after the initializer.
    if !product
        .syntax()
        .text_range()
        .contains_range(len.syntax().text_range())
    {
        let Expr::PathExpr(path) = &receiver else {
            return Ok(None);
        };
        let path = path.path().ok_or(Reason::NoNode)?;
        let Some(PathResolution::Local(original)) = sema.resolve_path(&path) else {
            return Ok(None);
        };
        let scope = sema.scope(product.syntax()).ok_or(Reason::Unresolved)?;
        if original.is_mut(sema.db)
            || !matches!(scope.speculative_resolve(&path), Some(PathResolution::Local(current)) if current == original)
        {
            return Ok(None);
        }
    }
    let mut ty = resolved_type(sema, &receiver)?;
    let mut references = 0u32;
    while let Some((target, _)) = ty.as_reference() {
        references = references.checked_add(1).ok_or(Reason::UnknownType)?;
        ty = target;
    }
    if ty.as_slice() != Some(element) {
        return Ok(None);
    }
    let library = if standard_library(sema, product.syntax())? {
        SliceLibrary::Std
    } else {
        SliceLibrary::Core
    };
    Ok(Some(SliceBytes {
        receiver: receiver.syntax().text().to_string(),
        references,
        library,
    }))
}
