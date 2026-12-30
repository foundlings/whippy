//! Check whether removing a trait method result cast leaves inference constrained.
use crate::{extraction::Sema, vector::unparen};
use ra_ap_hir::{AsAssocItem, AssocItemContainer, CallableKind, Function, PathResolution};
use ra_ap_syntax::{
    AstNode, SyntaxNode,
    ast::{self, HasGenericArgs},
};
use whippy_evidence::Reason;

fn explicit_generics(list: Option<ast::GenericArgList>) -> bool {
    let Some(list) = list else {
        return false;
    };
    let mut has_type_or_const = false;
    for arg in list.generic_args() {
        match arg {
            ast::GenericArg::TypeArg(ty) => {
                if ty
                    .syntax()
                    .descendants()
                    .any(|node| ast::InferType::can_cast(node.kind()))
                {
                    return false;
                }
                has_type_or_const = true;
            },
            ast::GenericArg::ConstArg(_) => has_type_or_const = true,
            ast::GenericArg::LifetimeArg(_) | ast::GenericArg::AssocTypeArg(_) => {},
        }
    }
    has_type_or_const
}

fn concrete_parameter(sema: &Sema<'_>, function: Function, index: usize, method: bool) -> bool {
    let parameters = if method {
        function.params_without_self(sema.db)
    } else {
        function.assoc_fn_params(sema.db)
    };
    parameters.get(index).is_some_and(|param| {
        let ty = param.ty();
        !ty.contains_unknown()
            && ty.generic_params(sema.db).is_empty()
            && ty.as_associated_type_parent_trait(sema.db).is_none()
    })
}

fn fixed_argument(sema: &Sema<'_>, list: &ast::ArgList, argument: &SyntaxNode) -> bool {
    let Some(index) = list.args().position(|arg| arg.syntax() == argument) else {
        return false;
    };
    let Some(parent) = list.syntax().parent() else {
        return false;
    };
    if let Some(call) = ast::MethodCallExpr::cast(parent.clone()) {
        return explicit_generics(call.generic_arg_list())
            || sema
                .resolve_method_call(&call)
                .is_some_and(|function| concrete_parameter(sema, function, index, true));
    }
    let Some(callee) = ast::CallExpr::cast(parent).and_then(|call| call.expr()) else {
        return false;
    };
    if let ast::Expr::PathExpr(path) = &callee
        && explicit_generics(
            path.path()
                .and_then(|path| path.segment())
                .and_then(|seg| seg.generic_arg_list()),
        )
    {
        return true;
    }
    sema.resolve_expr_as_callable(&callee)
        .is_some_and(|callable| {
            matches!(callable.kind(), CallableKind::Function(function)
            if concrete_parameter(sema, function, index, false))
        })
}

fn forwarded_block(sema: &Sema<'_>, binding: &ast::LetStmt) -> Option<ast::BlockExpr> {
    let ast::Pat::IdentPat(binding_name) = binding.pat()? else {
        return None;
    };
    let local = sema.to_def(&binding_name)?;
    let list = binding.syntax().parent().and_then(ast::StmtList::cast)?;
    let ast::Expr::PathExpr(tail) = list.tail_expr().and_then(unparen)? else {
        return None;
    };
    if sema.resolve_path(&tail.path()?)? != PathResolution::Local(local) {
        return None;
    }
    list.syntax().parent().and_then(ast::BlockExpr::cast)
}

fn fixed_context(sema: &Sema<'_>, cast: &ast::CastExpr) -> bool {
    let mut current = cast.syntax().clone();
    let mut constrained = true;
    while let Some(parent) = current.parent() {
        if ast::ParenExpr::can_cast(parent.kind()) || ast::FieldExpr::can_cast(parent.kind()) {
            current = parent;
        } else if let Some(binary) = ast::BinExpr::cast(parent.clone()) {
            let peer = binary
                .lhs()
                .filter(|left| left.syntax() != &current)
                .or_else(|| binary.rhs());
            constrained &= peer
                .and_then(|peer| sema.type_of_expr(&peer))
                .is_some_and(|info| info.original.as_builtin().is_some());
            current = parent;
        } else if let Some(list) = ast::ArgList::cast(parent.clone()) {
            if fixed_argument(sema, &list, &current) {
                return true;
            }
            constrained = false;
            let Some(call) = parent.parent() else {
                return false;
            };
            current = call;
        } else if let Some(binding) = ast::LetStmt::cast(parent.clone()) {
            let Some(block) = forwarded_block(sema, &binding) else {
                return true;
            };
            current = block.syntax().clone();
        } else {
            return ast::ExprStmt::can_cast(parent.kind())
                || (constrained
                    && ast::MethodCallExpr::cast(parent).is_some_and(|call| {
                        call.receiver()
                            .is_some_and(|receiver| receiver.syntax() == &current)
                    }));
        }
    }
    false
}

pub(crate) fn check(sema: &Sema<'_>, cast: &ast::CastExpr) -> Result<bool, Reason> {
    let Some(ast::Expr::MethodCallExpr(call)) = cast.expr().and_then(unparen) else {
        return Ok(false);
    };
    let function = sema.resolve_method_call(&call).ok_or(Reason::Unresolved)?;
    let is_trait = function.as_assoc_item(sema.db).is_some_and(|item| {
        matches!(item.container(sema.db), AssocItemContainer::Trait(_))
            || item.implemented_trait(sema.db).is_some()
    });
    Ok(is_trait && fixed_context(sema, cast))
}
