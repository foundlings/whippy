//! A synchronous consumer with only a callable bound can accept a short reborrow.
use ra_ap_hir::{
    AsAssocItem, CaptureKind, Function, LangItem, ModuleDef, PathResolution, Semantics, Trait, Type,
};
use ra_ap_ide_db::RootDatabase;
use ra_ap_syntax::{
    AstNode,
    ast::{self, HasGenericParams, HasTypeBounds},
};
use whippy_evidence::{ForwardingModel, Reason};

type Sema<'db> = Semantics<'db, RootDatabase>;

fn sole_bound(sema: &Sema<'_>, function: Function, declaration: &ast::Fn) -> Option<ast::Path> {
    if declaration.where_clause().is_some() {
        return None;
    }
    let mut params = declaration.param_list()?.params();
    let ty = params.next()?.ty()?;
    if params.next().is_some() {
        return None;
    }
    let bounds = if let ast::Type::ImplTraitType(opaque) = ty {
        opaque.type_bound_list()?
    } else {
        let mut generics = declaration.generic_param_list()?.generic_params();
        let ast::GenericParam::TypeParam(parameter) = generics.next()? else {
            return None;
        };
        let formal = function.params_without_self(sema.db);
        if generics.next().is_some()
            || formal.first()?.ty().as_type_param(sema.db)? != sema.to_def(&parameter)?
        {
            return None;
        }
        parameter.type_bound_list()?
    };
    let mut bounds = bounds.bounds();
    let bound = bounds.next()?;
    if bounds.next().is_some() || bound.for_binder().is_some() {
        return None;
    }
    let ast::Type::PathType(ty) = bound.ty()? else {
        return None;
    };
    let path = ty.path()?;
    let segment = path.segment()?;
    if segment
        .parenthesized_arg_list()?
        .type_args()
        .next()
        .is_some()
    {
        return None;
    }
    Some(path)
}

fn static_reference(ret: &ast::RetType) -> bool {
    matches!(ret.ty(), Some(ast::Type::RefType(reference))
        if reference.mut_token().is_none()
        && reference.lifetime().and_then(|lt| lt.lifetime_ident_token()).is_some_and(|token| token.text() == "'static"))
}

// Peeling user-defined wrappers can change when dereference runs. Only
// the explicit Clippy profile reports that case.
fn borrowed_function<'db>(
    sema: &Sema<'db>,
    callback: &Type<'db>,
    expected: &ast::RetType,
    output: &Type<'db>,
    model: ForwardingModel,
) -> Result<bool, Reason> {
    let db = sema.db;
    if !callback.is_reference()
        || callback.is_mutable_reference()
        || !static_reference(expected)
        || !output.is_reference()
        || !crate::forwarding::stable_type(sema, &output.strip_reference())
    {
        return Ok(false);
    }
    if sema
        .resolve_type(&expected.ty().ok_or(Reason::NoNode)?)
        .as_ref()
        != Some(output)
    {
        return Ok(false);
    }
    if model == ForwardingModel::Clippy
        && crate::forwarding_deref::static_pointer(sema, callback, output)
    {
        return Ok(true);
    }
    let Some(function) = callback
        .strip_reference()
        .as_callable(db)
        .and_then(|callee| callee.as_function())
    else {
        return Ok(false);
    };
    let Some(declaration) = crate::forwarding::safe_function(sema, function)? else {
        return Ok(false);
    };
    Ok(function.as_assoc_item(db).is_none()
        && declaration.generic_param_list().is_none()
        && declaration
            .ret_type()
            .as_ref()
            .is_some_and(static_reference))
}

pub fn accepts<'db>(
    sema: &Sema<'db>,
    wrapper: &ast::ClosureExpr,
    callback: &Type<'db>,
    capture: CaptureKind,
    output: &Type<'db>,
    model: ForwardingModel,
) -> Result<bool, Reason> {
    let Some(call) = wrapper
        .syntax()
        .parent()
        .and_then(ast::ArgList::cast)
        .and_then(|args| args.syntax().parent())
        .and_then(ast::CallExpr::cast)
    else {
        return Ok(false);
    };
    let Some(ast::Expr::PathExpr(path)) = call.expr() else {
        return Ok(false);
    };
    if path
        .syntax()
        .descendants()
        .any(|node| ast::GenericArgList::can_cast(node.kind()))
    {
        return Ok(false);
    }
    let Some(PathResolution::Def(ModuleDef::Function(function))) =
        sema.resolve_path(&path.path().ok_or(Reason::NoNode)?)
    else {
        return Ok(false);
    };
    let db = sema.db;
    if function.as_assoc_item(db).is_some() || !function.ret_type(db).is_unit() {
        return Ok(false);
    }
    let Some(declaration) = crate::forwarding::safe_function(sema, function)? else {
        return Ok(false);
    };
    let Some(bound) = sole_bound(sema, function, &declaration) else {
        return Ok(false);
    };
    let Some(PathResolution::Def(ModuleDef::Trait(required))) = sema.resolve_path(&bound) else {
        return Ok(false);
    };
    let krate = function.module(db).krate(db);
    if let Some(ret) = bound.segment().and_then(|segment| segment.ret_type()) {
        return Ok(capture == CaptureKind::SharedRef
            && Trait::lang(db, krate, LangItem::Fn) == Some(required)
            && borrowed_function(sema, callback, &ret, output, model)?);
    }
    if !output.is_unit()
        || ![LangItem::FnMut, LangItem::FnOnce]
            .into_iter()
            .any(|item| Trait::lang(db, krate, item) == Some(required))
    {
        return Ok(false);
    }
    // Only Fn and FnMut support repeated invocation through a borrow.
    let item = if capture == CaptureKind::MutableRef {
        LangItem::FnMut
    } else {
        LangItem::Fn
    };
    let callable = Trait::lang(db, krate, item).ok_or(Reason::Unresolved)?;
    Ok(callback.impls_trait(db, callable, &[Type::new_unit(db)]))
}
