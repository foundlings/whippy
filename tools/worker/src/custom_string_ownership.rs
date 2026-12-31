//! Prove borrowed string alternatives for custom standard ToString implementations.
use ra_ap_hir::{BuiltinType, CallableKind, Impl, ModuleDef, Type};
use ra_ap_syntax::{AstNode, SyntaxNode, ast};
use whippy_evidence::Reason;

use crate::{extraction::Sema, unnecessary_to_owned::independent_borrow_bound};

pub(crate) fn check(
    sema: &Sema<'_>,
    call: &ast::MethodCallExpr,
    parent: &SyntaxNode,
) -> Result<bool, Reason> {
    let receiver = call.receiver().ok_or(Reason::NoNode)?;
    let receiver = sema
        .type_of_expr(&receiver)
        .ok_or(Reason::UnknownType)?
        .original;
    if !as_ref_str(sema, &receiver) {
        return Ok(false);
    }
    if let Some(split) = ast::MethodCallExpr::cast(parent.clone()) {
        return Ok(split.name_ref().is_some_and(|name| name.text() == "split")
            && split
                .receiver()
                .and_then(crate::extraction::ungroup)
                .is_some_and(|value| value.syntax() == call.syntax())
            && sema
                .resolve_method_call(&split)
                .and_then(|function| crate::string_facts::inherent_type(sema.db, function))
                .is_some_and(|owner| owner.is_str()));
    }
    if let Some(reference) = ast::RefExpr::cast(parent.clone()) {
        if reference.raw_token().is_some() || reference.mut_token().is_some() {
            return Ok(false);
        }
        let expr = ast::Expr::RefExpr(reference);
        if sema
            .type_of_expr(&expr)
            .and_then(|types| types.adjusted)
            .is_some_and(|target| {
                target.is_reference()
                    && !target.is_mutable_reference()
                    && target.strip_references().is_str()
            })
        {
            return Ok(true);
        }
        return Ok(independent_argument(sema, expr.syntax()));
    }
    Ok(receiver.is_copy(sema.db) && independent_argument(sema, call.syntax()))
}

fn as_ref_str(sema: &Sema<'_>, receiver: &Type<'_>) -> bool {
    let db = sema.db;
    let base = receiver.strip_references();
    let Some(target) = BuiltinType::str().ty(db).try_rebase_into(db, &base) else {
        return false;
    };
    Impl::all_for_type(db, base.clone())
        .into_iter()
        .any(|item| {
            item.trait_(db).is_some_and(|trait_| {
                crate::definition::builtin_path(db, ModuleDef::Trait(trait_)).as_deref()
                    == Some("convert::AsRef")
                    && base.impls_trait(db, trait_, std::slice::from_ref(&target))
            })
        })
}

fn independent_argument(sema: &Sema<'_>, expr: &SyntaxNode) -> bool {
    let argument = expr
        .ancestors()
        .take_while(|node| node == expr || ast::ParenExpr::can_cast(node.kind()))
        .last();
    let Some(argument) = argument else {
        return false;
    };
    let Some(args) = argument.parent().and_then(ast::ArgList::cast) else {
        return false;
    };
    let Some(index) = args.args().position(|expr| expr.syntax() == &argument) else {
        return false;
    };
    let Some(call) = args.syntax().parent().and_then(ast::Expr::cast) else {
        return false;
    };
    #[expect(
        clippy::wildcard_enum_match_arm,
        reason = "Other expressions do not resolve a string conversion call"
    )]
    let function = match call {
        ast::Expr::CallExpr(ref call) => call
            .expr()
            .and_then(|callee| sema.resolve_expr_as_callable(&callee))
            .and_then(|callable| match callable.kind() {
                CallableKind::Function(function) => Some(function),
                CallableKind::TupleStruct(_)
                | CallableKind::TupleEnumVariant(_)
                | CallableKind::Closure(_)
                | CallableKind::FnPtr
                | CallableKind::FnImpl(_) => None,
            }),
        ast::Expr::MethodCallExpr(ref call) => sema.resolve_method_call(call),
        _ => None,
    };
    let Some(function) = function.filter(|function| !function.is_async(sema.db)) else {
        return false;
    };
    let Some(written) = sema.source(function).map(|source| source.value) else {
        return false;
    };
    let Some(parameter) = written
        .param_list()
        .and_then(|list| list.params().nth(index))
        .and_then(|parameter| parameter.ty())
    else {
        return false;
    };
    let bound = independent_borrow_bound(&written, index, &parameter)
        .or_else(|| crate::boxed_string_argument::bound(sema, &call, &written, &parameter));
    let Some(bound) = bound else {
        return false;
    };
    let Some(ast::Type::PathType(path)) = bound.ty() else {
        return false;
    };
    let Some(path) = path.path() else {
        return false;
    };
    let Some(owner) = sema.resolve_trait(&path) else {
        return false;
    };
    crate::definition::builtin_path(sema.db, ModuleDef::Trait(owner)).as_deref()
        == Some("convert::AsRef")
        && crate::unnecessary_to_owned::bound_target(
            &bound,
            crate::unnecessary_to_owned::BorrowTrait::AsRef,
        )
        .and_then(|target| sema.resolve_type(&target))
        .is_some_and(|target| target.is_str())
}
