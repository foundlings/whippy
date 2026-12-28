//! Inferred type equality erases regions. Require both written signatures
//! to say 'static before forwarding a borrowed Option fallback.
use ra_ap_hir::{Adt, AsAssocItem, ModuleDef, PathResolution, Semantics, Type};
use ra_ap_ide_db::RootDatabase;
use ra_ap_syntax::{
    AstNode, ast,
    ast::{HasGenericArgs, HasGenericParams},
};
use whippy_evidence::{Definition, Origin, Owner, Reason};

type Sema<'db> = Semantics<'db, RootDatabase>;

fn written_static(sema: &Sema<'_>, ty: ast::Type, option: Adt) -> Option<()> {
    let ast::Type::PathType(ty) = ty else {
        return None;
    };
    let path = ty.path()?;
    let PathResolution::Def(ModuleDef::Adt(item)) = sema.resolve_path(&path)? else {
        return None;
    };
    if item != option {
        return None;
    }
    let mut args = path.segment()?.generic_arg_list()?.generic_args();
    let ast::GenericArg::TypeArg(arg) = args.next()? else {
        return None;
    };
    let ast::Type::RefType(reference) = arg.ty()? else {
        return None;
    };
    (args.next().is_none()
        && reference.mut_token().is_none()
        && reference.lifetime()?.lifetime_ident_token()?.text() == "'static")
        .then_some(())
}

fn binding_type(sema: &Sema<'_>, receiver: ast::Expr) -> Option<ast::Type> {
    let ast::Expr::PathExpr(expr) = receiver else {
        return None;
    };
    let PathResolution::Local(local) = sema.resolve_path(&expr.path()?)? else {
        return None;
    };
    let source = local.primary_source(sema.db);
    sema.parse_or_expand(source.source.file_id);
    let binding = source.as_ident_pat()?;
    if binding.ref_token().is_some() || binding.pat().is_some() {
        return None;
    }
    let parent = binding.syntax().parent()?;
    if let Some(stmt) = ast::LetStmt::cast(parent.clone()) {
        return stmt.ty();
    }
    ast::Param::cast(parent)?.ty()
}

pub fn proven<'db>(
    sema: &Sema<'db>,
    wrapper: &ast::ClosureExpr,
    definition: PathResolution<'db>,
    output: &Type<'db>,
) -> Result<bool, Reason> {
    let Some(consumer) = wrapper
        .syntax()
        .parent()
        .and_then(ast::ArgList::cast)
        .and_then(|list| list.syntax().parent())
        .and_then(ast::MethodCallExpr::cast)
    else {
        return Ok(false);
    };
    if !consumer
        .name_ref()
        .is_some_and(|name| name.text() == "or_else")
    {
        return Ok(false);
    }
    let PathResolution::Def(ModuleDef::Function(function)) = definition else {
        return Ok(false);
    };
    let Some(source) = crate::forwarding::safe_function(sema, function)? else {
        return Ok(false);
    };
    if source.generic_param_list().is_some() || function.as_assoc_item(sema.db).is_some() {
        return Ok(false);
    }
    let Some(option) = output.as_adt() else {
        return Ok(false);
    };
    let Some(inner) = output.type_arguments().next() else {
        return Ok(false);
    };
    if !inner.is_reference() || !crate::forwarding::stable_type(sema, &inner.strip_reference()) {
        return Ok(false);
    }
    if !matches!(crate::definition::method(sema, &consumer),
        Some(Definition::Method {owner: Owner::Inherent {origin: Origin::Builtin, path}, ..}) if path == "option::Option")
    {
        return Ok(false);
    }
    let receiver = consumer.receiver().ok_or(Reason::NoNode)?;
    let ty = sema.type_of_expr(&receiver).ok_or(Reason::UnknownType)?;
    if ty.original != *output {
        return Ok(false);
    }
    Ok(binding_type(sema, receiver)
        .and_then(|ty| written_static(sema, ty, option))
        .is_some()
        && source
            .ret_type()
            .and_then(|ret| ret.ty())
            .and_then(|ty| written_static(sema, ty, option))
            .is_some())
}
