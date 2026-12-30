use ra_ap_hir::{Adjust, AsAssocItem, AutoBorrow, BuiltinType, ModuleDef, PathResolution, Type};
use ra_ap_syntax::{
    AstNode, SourceFile, ast,
    ast::{HasGenericArgs, HasGenericParams, HasName, HasTypeBounds},
};
use whippy_evidence::{Answer, Reason, Span};

use crate::{
    extraction::{self, Sema},
    implicit_clone::{Conversion, conversion},
};

pub fn of(sema: &Sema<'_>, source: &SourceFile, span: Span) -> Result<Answer, Reason> {
    let call = extraction::call(source, span)?;
    let function = sema.resolve_method_call(&call).ok_or(Reason::Unresolved)?;
    if matches!(function.name(sema.db).as_str(), "copied" | "cloned") {
        return Ok(Answer::Holds(crate::borrowed_loop_adapter::check(
            sema, &call, function,
        )?));
    }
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
    if conversion == Conversion::String
        && !function.module(sema.db).krate(sema.db).is_builtin(sema.db)
        && crate::custom_string_ownership::check(sema, &call, &parent)?
    {
        return Ok(Answer::Holds(true));
    }
    if crate::utf8_ownership::check(sema, &call, &parent, conversion)? {
        return Ok(Answer::Holds(true));
    }
    if crate::slice_ownership_iteration::check(sema, &call, &parent, conversion)? {
        return Ok(Answer::Holds(true));
    }
    if let Some(split) = ast::MethodCallExpr::cast(parent.clone()) {
        return Ok(Answer::Holds(before_split(
            sema, &call, &split, conversion,
        )?));
    }
    if crate::set_key_ownership::check(sema, &call, &parent, conversion)? {
        return Ok(Answer::Holds(true));
    }
    if generic_argument(sema, &call, conversion)? {
        return Ok(Answer::Holds(true));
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

fn generic_argument(
    sema: &Sema<'_>,
    conversion_call: &ast::MethodCallExpr,
    conversion: Conversion,
) -> Result<bool, Reason> {
    let mut argument = conversion_call.syntax().clone();
    while let Some(parent) = argument
        .parent()
        .filter(|node| ast::ParenExpr::can_cast(node.kind()))
    {
        argument = parent;
    }
    let Some(arguments) = ast::ArgList::cast(argument.parent().ok_or(Reason::NoNode)?) else {
        return Ok(false);
    };
    let Some(index) = arguments.args().position(|item| *item.syntax() == argument) else {
        return Ok(false);
    };
    let Some(ast::Expr::CallExpr(parent)) =
        ast::Expr::cast(arguments.syntax().parent().ok_or(Reason::NoNode)?)
    else {
        return Ok(false);
    };
    let Some(ast::Expr::PathExpr(callee)) = parent.expr() else {
        return Ok(false);
    };
    let Some(PathResolution::Def(ModuleDef::Function(function))) =
        callee.path().and_then(|path| sema.resolve_path(&path))
    else {
        return Ok(false);
    };
    if function.as_assoc_item(sema.db).is_some() {
        return Ok(false);
    }
    if function.is_async(sema.db) {
        return Ok(false);
    }
    let Some(written) = sema.source(function).map(|source| source.value) else {
        return Ok(false);
    };
    let Some(parameter) = written
        .param_list()
        .and_then(|list| list.params().nth(index))
        .and_then(|parameter| parameter.ty())
    else {
        return Ok(false);
    };
    let Some(bound) = independent_borrow_bound(&written, index, &parameter) else {
        return Ok(crate::opaque_tail_ownership::check(
            sema,
            conversion_call,
            &parent,
            &written,
            &parameter,
            conversion,
        )
        .is_some());
    };
    let Some(trait_type) = bound.ty().and_then(|ty| match ty {
        ast::Type::PathType(path) => path.path(),
        ast::Type::ArrayType(_)
        | ast::Type::DynTraitType(_)
        | ast::Type::FnPtrType(_)
        | ast::Type::ForType(_)
        | ast::Type::ImplTraitType(_)
        | ast::Type::InferType(_)
        | ast::Type::MacroType(_)
        | ast::Type::NeverType(_)
        | ast::Type::ParenType(_)
        | ast::Type::PatternType(_)
        | ast::Type::PtrType(_)
        | ast::Type::RefType(_)
        | ast::Type::SliceType(_)
        | ast::Type::TupleType(_) => None,
    }) else {
        return Ok(false);
    };
    let Some(trait_item) = sema.resolve_trait(&trait_type) else {
        return Ok(false);
    };
    if !trait_item
        .module(sema.db)
        .krate(sema.db)
        .is_builtin(sema.db)
    {
        return Ok(false);
    }
    let kind = match trait_item.name(sema.db).as_str() {
        "AsRef" => BorrowTrait::AsRef,
        "Deref" => BorrowTrait::Deref,
        _ => return Ok(false),
    };
    let Some(receiver) = conversion_call.receiver() else {
        return Err(Reason::NoNode);
    };
    let receiver_type = sema
        .type_of_expr(&receiver)
        .ok_or(Reason::UnknownType)?
        .original;
    if conversion == Conversion::String && !string_like(sema, &receiver_type, trait_item, kind) {
        return Ok(false);
    }
    if kind == BorrowTrait::Deref && !receiver_type.is_copy(sema.db) {
        return Ok(false);
    }
    let Some(target) = bound_target(&bound, kind) else {
        return Ok(false);
    };
    if !independent_target_parameter(&written, index, &target) {
        return Ok(false);
    }
    let trait_target = sema.resolve_type(&target);
    if kind == BorrowTrait::AsRef {
        let target_type = if let Some(target_type) =
            trait_target.filter(|ty| ty.generic_params(sema.db).is_empty())
        {
            let Some(target_type) = target_type.try_rebase_into(sema.db, &receiver_type) else {
                return Ok(false);
            };
            target_type
        } else if ast::SliceType::can_cast(target.syntax().kind()) {
            let Some(target_type) = slice_target(sema, &receiver_type) else {
                return Ok(false);
            };
            target_type
        } else {
            return Ok(false);
        };
        return Ok(receiver_type.impls_trait(sema.db, trait_item, &[target_type]));
    }
    let deref_targets = receiver_type.autoderef(sema.db).skip(1).collect::<Vec<_>>();
    if deref_targets.is_empty() {
        return Ok(false);
    }
    if let Some(target_type) = trait_target.filter(|ty| ty.generic_params(sema.db).is_empty()) {
        let Some(target_type) = target_type.try_rebase_into(sema.db, &receiver_type) else {
            return Ok(false);
        };
        return Ok(deref_targets.contains(&target_type));
    }
    Ok(ast::SliceType::can_cast(target.syntax().kind())
        && deref_targets.iter().any(|ty| ty.as_slice().is_some()))
}

fn string_like(
    sema: &Sema<'_>,
    receiver_type: &Type<'_>,
    trait_item: ra_ap_hir::Trait,
    kind: BorrowTrait,
) -> bool {
    if receiver_type.autoderef(sema.db).any(|ty| ty.is_str()) {
        return true;
    }
    if kind != BorrowTrait::AsRef {
        return false;
    }
    let Some(string_type) = BuiltinType::str()
        .ty(sema.db)
        .try_rebase_into(sema.db, receiver_type)
    else {
        return false;
    };
    receiver_type.impls_trait(sema.db, trait_item, &[string_type])
}

fn slice_target<'db>(sema: &Sema<'db>, receiver_type: &Type<'db>) -> Option<Type<'db>> {
    receiver_type
        .autoderef(sema.db)
        .skip(1)
        .find(|ty| ty.as_slice().is_some())
        .or_else(|| {
            receiver_type
                .strip_references()
                .as_array(sema.db)
                .map(|(element, _)| Type::new_slice(sema.db, element))
        })
}

fn independent_target_parameter(written: &ast::Fn, index: usize, target: &ast::Type) -> bool {
    let Some(generics) = written.generic_param_list() else {
        return true;
    };
    for name in target.syntax().descendants().filter_map(ast::NameRef::cast) {
        let Some(generic) = generics
            .generic_params()
            .find_map(|parameter| match parameter {
                ast::GenericParam::TypeParam(parameter)
                    if parameter
                        .name()
                        .is_some_and(|candidate| candidate.text() == name.text()) =>
                {
                    Some(parameter)
                },
                ast::GenericParam::ConstParam(_)
                | ast::GenericParam::LifetimeParam(_)
                | ast::GenericParam::TypeParam(_) => None,
            })
        else {
            continue;
        };
        let name = name.text();
        if generic.type_bound_list().is_some()
            || written.param_list().is_some_and(|params| {
                params.params().enumerate().any(|(other_index, parameter)| {
                    other_index != index
                        && parameter.ty().is_some_and(|ty| {
                            ty.syntax()
                                .descendants()
                                .filter_map(ast::NameRef::cast)
                                .any(|other| other.text() == name)
                        })
                })
            })
            || written.ret_type().is_some_and(|return_type| {
                return_type.ty().is_some_and(|ty| {
                    ty.syntax()
                        .descendants()
                        .filter_map(ast::NameRef::cast)
                        .any(|other| other.text() == name)
                })
            })
            || written.where_clause().is_some_and(|clause| {
                clause
                    .syntax()
                    .descendants()
                    .filter_map(ast::NameRef::cast)
                    .any(|other| other.text() == name)
            })
        {
            return false;
        }
    }
    true
}

pub(crate) fn independent_borrow_bound(
    written: &ast::Fn,
    index: usize,
    parameter: &ast::Type,
) -> Option<ast::TypeBound> {
    let bound = if let ast::Type::ImplTraitType(opaque) = parameter {
        let mut bounds = opaque.type_bound_list()?.bounds();
        let bound = bounds.next()?;
        if bounds.next().is_some() {
            return None;
        }
        bound
    } else {
        let name = crate::iterator_argument::single_name(parameter)?;
        let generic = written
            .generic_param_list()?
            .generic_params()
            .find_map(|parameter| match parameter {
                ast::GenericParam::TypeParam(parameter)
                    if parameter
                        .name()
                        .is_some_and(|candidate| candidate.text() == name.text()) =>
                {
                    Some(parameter)
                },
                ast::GenericParam::ConstParam(_)
                | ast::GenericParam::LifetimeParam(_)
                | ast::GenericParam::TypeParam(_) => None,
            })?;
        let mut bounds = generic.type_bound_list()?.bounds();
        let bound = bounds.next()?;
        if bounds.next().is_some() {
            return None;
        }
        let params = written.param_list()?.params().collect::<Vec<_>>();
        if params.iter().enumerate().any(|(other_index, parameter)| {
            other_index != index
                && parameter.ty().is_some_and(|ty| {
                    ty.syntax()
                        .descendants()
                        .filter_map(ast::NameRef::cast)
                        .any(|other| other.text() == name.text())
                })
        }) || written.ret_type().is_some_and(|return_type| {
            return_type.ty().is_some_and(|ty| {
                ty.syntax()
                    .descendants()
                    .filter_map(ast::NameRef::cast)
                    .any(|other| other.text() == name.text())
            })
        }) || written.where_clause().is_some_and(|clause| {
            clause
                .syntax()
                .descendants()
                .filter_map(ast::NameRef::cast)
                .any(|other| other.text() == name.text())
        }) {
            return None;
        }
        bound
    };
    Some(bound)
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum BorrowTrait {
    AsRef,
    Deref,
}

pub(crate) fn bound_target(bound: &ast::TypeBound, kind: BorrowTrait) -> Option<ast::Type> {
    let ast::Type::PathType(path) = bound.ty()? else {
        return None;
    };
    let args = path.path()?.segment()?.generic_arg_list()?;
    for argument in args.generic_args() {
        match argument {
            ast::GenericArg::TypeArg(argument) if kind == BorrowTrait::AsRef => {
                return argument.ty();
            },
            ast::GenericArg::AssocTypeArg(argument)
                if kind == BorrowTrait::Deref
                    && argument
                        .name_ref()
                        .is_some_and(|name| name.text() == "Target") =>
            {
                return argument.ty();
            },
            ast::GenericArg::AssocTypeArg(_)
            | ast::GenericArg::ConstArg(_)
            | ast::GenericArg::LifetimeArg(_)
            | ast::GenericArg::TypeArg(_) => {},
        }
    }
    None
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
