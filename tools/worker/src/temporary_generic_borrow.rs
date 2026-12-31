//! Prove one borrowed standard String temporary reaches a supported AsRef parameter.
use ra_ap_hir::{AsAssocItem, ModuleDef, PathResolution, Semantics, Trait, Type};
use ra_ap_ide_db::RootDatabase;
use ra_ap_syntax::{
    AstNode, SourceFile, ast,
    ast::{HasGenericArgs, HasGenericParams, HasName, HasTypeBounds},
};
use whippy_evidence::{Answer, Reason, Span, StandardItem};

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
    let output = sema
        .type_of_expr(&value)
        .ok_or(Reason::UnknownType)?
        .original;
    if !standard_string_type(sema, &output) || !standard_string_producer(sema, source, &value)? {
        return Ok(Answer::Holds(false));
    }

    let Some(arguments) = ast::ArgList::cast(argument.syntax().parent().ok_or(Reason::NoNode)?)
    else {
        return Ok(Answer::Holds(false));
    };
    let Some(index) = arguments
        .args()
        .position(|item| item.syntax() == argument.syntax())
    else {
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
    let path = callee.path().ok_or(Reason::NoNode)?;
    if path
        .segment()
        .is_some_and(|segment| segment.generic_arg_list().is_some())
    {
        return Ok(Answer::Holds(false));
    }
    let Some(resolution) = sema.resolve_path(&path) else {
        return Err(Reason::Unresolved);
    };
    let PathResolution::Def(ModuleDef::Function(function)) = resolution else {
        return Ok(Answer::Holds(false));
    };
    if function.as_assoc_item(sema.db).is_some() {
        return Ok(Answer::Holds(false));
    }

    let std_write = definition::builtin_path(sema.db, ModuleDef::Function(function)).as_deref()
        == Some("fs::write");
    if std_write && index != 1 {
        return Ok(Answer::Holds(false));
    }
    let Some(written) = sema.source(function).map(|source| source.value) else {
        return Err(Reason::Unresolved);
    };
    if written.where_clause().is_some()
        || (!std_write
            && written
                .generic_param_list()
                .is_some_and(|list| list.generic_params().next().is_some()))
    {
        return Ok(Answer::Holds(false));
    }
    let Some(parameter) = written
        .param_list()
        .and_then(|list| list.params().nth(index))
        .and_then(|parameter| parameter.ty())
    else {
        return Ok(Answer::Holds(false));
    };
    let Some((trait_, target)) = as_ref_requirement(sema, &written, &parameter, std_write)? else {
        return Ok(Answer::Holds(false));
    };
    let supported_target = (!std_write && target.is_str())
        || target
            .as_slice()
            .and_then(|element| element.as_builtin())
            .is_some_and(|element| element.name().as_str() == "u8");
    if !supported_target {
        return Ok(Answer::Holds(false));
    }
    Ok(Answer::Holds(output.impls_trait(
        sema.db,
        trait_,
        &[target],
    )))
}

fn standard_string_type(sema: &Semantics<'_, RootDatabase>, ty: &Type<'_>) -> bool {
    let Some(adt) = ty.as_adt() else {
        return false;
    };
    definition::builtin_path(sema.db, ModuleDef::Adt(adt)).as_deref() == Some("string::String")
}

fn standard_string_producer(
    sema: &Semantics<'_, RootDatabase>,
    source: &SourceFile,
    expression: &ast::Expr,
) -> Result<bool, Reason> {
    let range = expression.syntax().text_range();
    let span = Span {
        start: range.start().into(),
        end: range.end().into(),
    };
    for expected in [
        StandardItem::StringNew,
        StandardItem::ToOwned,
        StandardItem::ToString,
    ] {
        match crate::standard_item::of(sema, source, span, expected)? {
            Answer::Holds(true) => return Ok(true),
            Answer::Holds(false) => {},
            _ => return Ok(false),
        }
    }
    Ok(false)
}

fn as_ref_requirement<'db>(
    sema: &Semantics<'db, RootDatabase>,
    function: &ast::Fn,
    parameter: &ast::Type,
    std_write: bool,
) -> Result<Option<(Trait, Type<'db>)>, Reason> {
    let bound_list = if let ast::Type::ImplTraitType(opaque) = parameter {
        if std_write {
            return Ok(None);
        }
        opaque.type_bound_list()
    } else if std_write {
        named_generic_bounds(function, parameter)
    } else {
        return Ok(None);
    };
    let mut bounds = bound_list.into_iter().flat_map(|list| list.bounds());
    let Some(bound) = bounds.next() else {
        return Ok(None);
    };
    if bounds.next().is_some()
        || bound.for_binder().is_some()
        || bound.question_mark_token().is_some()
    {
        return Ok(None);
    }
    let Some(ast::Type::PathType(path_type)) = bound.ty() else {
        return Ok(None);
    };
    let Some(path) = path_type.path() else {
        return Err(Reason::NoNode);
    };
    let Some(trait_) = sema.resolve_trait(&path) else {
        return Err(Reason::Unresolved);
    };
    if !builtin_trait(sema, trait_, "convert::AsRef") {
        return Ok(None);
    }
    let Some(list) = path
        .segment()
        .and_then(|segment| segment.generic_arg_list())
    else {
        return Ok(None);
    };
    let mut arguments = list.generic_args();
    let Some(ast::GenericArg::TypeArg(target)) = arguments.next() else {
        return Ok(None);
    };
    if arguments.next().is_some() {
        return Ok(None);
    }
    target
        .ty()
        .and_then(|ty| sema.resolve_type(&ty))
        .map(|target| Some((trait_, target)))
        .ok_or(Reason::Unresolved)
}

fn named_generic_bounds(
    function: &ast::Fn,
    parameter: &ast::Type,
) -> Option<ra_ap_syntax::ast::TypeBoundList> {
    let ast::Type::PathType(path) = parameter else {
        return None;
    };
    let name = path.path()?.as_single_name_ref()?;
    let ast::GenericParam::TypeParam(generic) = function
        .generic_param_list()?
        .generic_params()
        .find(|parameter| {
            matches!(parameter, ast::GenericParam::TypeParam(ty)
            if ty.name().is_some_and(|candidate| candidate.text() == name.text()))
        })?
    else {
        return None;
    };
    generic.type_bound_list()
}

fn builtin_trait(sema: &Semantics<'_, RootDatabase>, trait_: Trait, path: &str) -> bool {
    let krate = trait_.module(sema.db).krate(sema.db);
    krate.is_builtin(sema.db)
        && ModuleDef::Trait(trait_)
            .canonical_path(sema.db, krate.edition(sema.db))
            .as_deref()
            == Some(path)
}
