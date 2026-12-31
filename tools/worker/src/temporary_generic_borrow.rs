//! Prove one borrowed standard String temporary satisfies a single standard AsRef bound.
use ra_ap_hir::{AsAssocItem, ModuleDef, PathResolution, Semantics, Trait};
use ra_ap_ide_db::RootDatabase;
use ra_ap_syntax::{AstNode, SourceFile, ast, ast::{HasGenericParams, HasName, HasTypeBounds}};
use whippy_evidence::{Answer, Reason, Span};

use crate::{answer::node, definition};

pub fn of(
    sema: &Semantics<'_, RootDatabase>,
    source: &SourceFile,
    span: Span,
) -> Result<Answer, Reason> {
    let argument = node::<ast::Expr>(source, span).ok_or(Reason::NoNode)?;
    let ast::Expr::RefExpr(borrow) = &argument else {
        return Ok(Answer::Holds(false));
    };
    if borrow.raw_token().is_some() || borrow.mut_token().is_some() {
        return Ok(Answer::Holds(false));
    }
    let value = borrow.expr().ok_or(Reason::NoNode)?;
    if !matches!(value, ast::Expr::CallExpr(_) | ast::Expr::MethodCallExpr(_)) {
        return Ok(Answer::Holds(false));
    }
    let result = sema.type_of_expr(&value).ok_or(Reason::UnknownType)?.original;
    let Some(string) = result.as_adt() else {
        return Ok(Answer::Holds(false));
    };
    let string_path = ModuleDef::Adt(string).canonical_path(
        sema.db,
        string.module(sema.db).krate(sema.db).edition(sema.db),
    );
    if string_path.as_deref() != Some("string::String")
        || !string.module(sema.db).krate(sema.db).is_builtin(sema.db)
        || !standard_string_constructor(sema, &value)
    {
        return Ok(Answer::Holds(false));
    }
    let Some(arguments) = ast::ArgList::cast(argument.syntax().parent().ok_or(Reason::NoNode)?)
    else {
        return Ok(Answer::Holds(false));
    };
    let Some(index) = arguments.args().position(|item| item.syntax() == argument.syntax()) else {
        return Ok(Answer::Holds(false));
    };
    let Some(ast::Expr::CallExpr(call)) =
        ast::Expr::cast(arguments.syntax().parent().ok_or(Reason::NoNode)?)
    else {
        return Ok(Answer::Holds(false));
    };
    let Some(ast::Expr::PathExpr(callee)) = call.expr() else {
        return Ok(Answer::Holds(false));
    };
    let Some(resolution) = callee.path().and_then(|path| sema.resolve_path(&path)) else {
        return Err(Reason::Unresolved);
    };
    let PathResolution::Def(ModuleDef::Function(function)) = resolution else {
        return Ok(Answer::Holds(false));
    };
    if function.as_assoc_item(sema.db).is_some() {
        return Ok(Answer::Holds(false));
    }
    let Some(written) = sema.source(function).map(|source| source.value) else {
        return Err(Reason::Unresolved);
    };
    if written.where_clause().is_some() {
        return Ok(Answer::Holds(false));
    }
    let Some(parameter) = written
        .param_list()
        .and_then(|list| list.params().nth(index))
        .and_then(|parameter| parameter.ty())
    else {
        return Ok(Answer::Holds(false));
    };
    let bound_list = match parameter {
        ast::Type::ImplTraitType(opaque) => opaque.type_bound_list(),
        ast::Type::PathType(path) => {
            let Some(name) = path.path().and_then(|path| path.as_single_name_ref()) else {
                return Ok(Answer::Holds(false));
            };
            let Some(ast::GenericParam::TypeParam(parameter)) = written
                .generic_param_list()
                .into_iter()
                .flat_map(|list| list.generic_params())
                .find(|parameter| matches!(parameter, ast::GenericParam::TypeParam(ty)
                    if ty.name().is_some_and(|candidate| candidate.text() == name.text())))
            else {
                return Ok(Answer::Holds(false));
            };
            parameter.type_bound_list()
        },
        _ => return Ok(Answer::Holds(false)),
    };
    let mut bounds = bound_list.into_iter().flat_map(|list| list.bounds());
    let Some(bound) = bounds.next() else {
        return Ok(Answer::Holds(false));
    };
    if bounds.next().is_some() || bound.for_binder().is_some() || bound.question_mark_token().is_some()
    {
        return Ok(Answer::Holds(false));
    }
    let Some(ast::Type::PathType(path)) = bound.ty() else {
        return Ok(Answer::Holds(false));
    };
    let Some(path) = path.path() else {
        return Err(Reason::NoNode);
    };
    let Some(trait_) = sema.resolve_trait(&path) else {
        return Err(Reason::Unresolved);
    };
    if !builtin_trait(sema, trait_, "convert::AsRef") {
        return Ok(Answer::Holds(false));
    }
    let Some(segment) = path.segment() else {
        return Err(Reason::NoNode);
    };
    let Some(list) = segment.generic_arg_list() else {
        return Ok(Answer::Holds(false));
    };
    let mut generic = list.generic_args();
    let Some(ast::GenericArg::TypeArg(target)) = generic.next() else {
        return Ok(Answer::Holds(false));
    };
    if generic.next().is_some() {
        return Ok(Answer::Holds(false));
    }
    let Some(target) = target.ty().and_then(|ty| sema.resolve_type(&ty)) else {
        return Err(Reason::Unresolved);
    };
    let target_written = bound.ty().ok_or(Reason::NoNode)?;
    let bytes_target = if let ast::Type::PathType(target_path) = target_written {
        target_path
            .path()
            .and_then(|path| path.segment())
            .and_then(|segment| segment.generic_arg_list())
            .and_then(|args| args.generic_args().next())
            .and_then(|argument| match argument {
                ast::GenericArg::TypeArg(ty) => ty.ty(),
                _ => None,
            })
            .is_some_and(|ty| matches!(ty, ast::Type::SliceType(slice)
                if slice.ty().is_some_and(|ty| matches!(ty, ast::Type::PathType(path)
                    if path.path().and_then(|path| path.as_single_name_ref()).is_some_and(|name| name.text() == "u8")))) )
            && target.as_slice().is_some_and(|element| element.is_int_or_uint())
    } else {
        false
    };
    let valid_target = target.is_str() || bytes_target;
    if !valid_target {
        return Ok(Answer::Holds(false));
    }
    Ok(Answer::Holds(result.impls_trait(sema.db, trait_, &[target])))
}

fn builtin_trait(sema: &Semantics<'_, RootDatabase>, trait_: Trait, path: &str) -> bool {
    let krate = trait_.module(sema.db).krate(sema.db);
    krate.is_builtin(sema.db)
        && ModuleDef::Trait(trait_)
            .canonical_path(sema.db, krate.edition(sema.db))
            .as_deref()
            == Some(path)
}

fn standard_string_constructor(
    sema: &Semantics<'_, RootDatabase>,
    call: &ast::Expr,
) -> bool {
    match call {
        ast::Expr::CallExpr(call) => matches!(
            definition::call(sema, call),
            Some(whippy_evidence::Definition::Method {
                owner: whippy_evidence::Owner::Inherent {
                    origin: whippy_evidence::Origin::Builtin,
                    path,
                },
                name,
            }) if path == "string::String" && name == "new"
        ),
        ast::Expr::MethodCallExpr(call) => {
            let Some(function) = sema.resolve_method_call(call) else {
                return false;
            };
            function.name(sema.db).as_str() == "to_owned"
                && definition::builtin_trait_method(sema.db, function, "borrow::ToOwned")
                || function.name(sema.db).as_str() == "to_string"
                && definition::builtin_trait_method(sema.db, function, "string::ToString")
        },
        _ => false,
    }
}
