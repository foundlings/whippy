//! Prove range arguments keep iterator semantics when made inclusive.
use ra_ap_hir::{HirFileId, ModuleDef, PathResolution};
use ra_ap_syntax::{AstNode, SourceFile, ast, ast::HasGenericArgs};
use whippy_evidence::{Answer, Reason, Span};

use crate::{definition, extraction::Sema, iterator_argument};

pub fn of(sema: &Sema<'_>, source: &SourceFile, span: Span) -> Result<Answer, Reason> {
    let range = crate::answer::node::<ast::RangeExpr>(source, span).ok_or(Reason::NoNode)?;
    let holds = match call_argument(&range) {
        Some((call, index)) => match call {
            ast::Expr::MethodCallExpr(method) => vec_drain(sema, &method, index)?,
            ast::Expr::CallExpr(call) => iterator_function(sema, &call, index)?,
            _ => false,
        },
        None => false,
    };
    Ok(Answer::Holds(holds))
}

fn call_argument(range: &ast::RangeExpr) -> Option<(ast::Expr, usize)> {
    let mut expression = ast::Expr::RangeExpr(range.clone());
    loop {
        if let Some(parent) = expression
            .syntax()
            .parent()
            .filter(|node| ast::ParenExpr::can_cast(node.kind()))
        {
            expression = ast::Expr::ParenExpr(ast::ParenExpr::cast(parent)?);
            continue;
        }
        if let Some(parent) = expression
            .syntax()
            .parent()
            .filter(|node| ast::StmtList::can_cast(node.kind()))
        {
            let statements = ast::StmtList::cast(parent)?;
            if statements.statements().next().is_some()
                || statements.tail_expr()?.syntax() != expression.syntax()
            {
                return None;
            }
            let block = ast::BlockExpr::cast(statements.syntax().parent()?)?;
            if block.modifier().is_some() {
                return None;
            }
            expression = ast::Expr::BlockExpr(block);
            continue;
        }
        break;
    }
    let list = ast::ArgList::cast(expression.syntax().parent()?)?;
    let index = list
        .args()
        .position(|argument| argument.syntax() == expression.syntax())?;
    let call = ast::Expr::cast(list.syntax().parent()?)?;
    Some((call, index))
}

fn vec_drain(sema: &Sema<'_>, call: &ast::MethodCallExpr, index: usize) -> Result<bool, Reason> {
    if index != 0
        || call.generic_arg_list().is_some()
        || call.name_ref().is_none_or(|name| name.text() != "drain")
    {
        return Ok(false);
    }
    let method = definition::method(sema, call).ok_or(Reason::Unresolved)?;
    Ok(matches!(
        method,
        whippy_evidence::Definition::Method {
            owner: whippy_evidence::Owner::Inherent {
                origin: whippy_evidence::Origin::Builtin,
                path,
            },
            name,
        } if path == "vec::Vec" && name == "drain"
    ))
}

fn iterator_function(sema: &Sema<'_>, call: &ast::CallExpr, index: usize) -> Result<bool, Reason> {
    let Some(ast::Expr::PathExpr(callee)) = call.expr() else {
        return Ok(false);
    };
    let Some(path) = callee.path() else {
        return Err(Reason::NoNode);
    };
    if path
        .syntax()
        .descendants()
        .filter_map(ast::PathSegment::cast)
        .any(|segment| segment.generic_arg_list().is_some())
    {
        return Ok(false);
    }
    let PathResolution::Def(ModuleDef::Function(function)) =
        sema.resolve_path(&path).ok_or(Reason::Unresolved)?
    else {
        return Ok(false);
    };
    if index != 0 || function.self_param(sema.db).is_some() {
        return Ok(false);
    }
    let Some(definition) = sema.source(function) else {
        return Err(Reason::NoNode);
    };
    if !matches!(definition.file_id, HirFileId::FileId(_))
        || definition.value.ret_type().is_some()
        || definition
            .value
            .param_list()
            .is_none_or(|list| list.params().count() != 1)
        || definition
            .value
            .syntax()
            .parent()
            .is_some_and(|node| ast::AssocItemList::can_cast(node.kind()))
    {
        return Ok(false);
    }
    let Some(parameter) = definition
        .value
        .param_list()
        .and_then(|parameters| parameters.params().nth(index))
        .and_then(|parameter| parameter.ty())
    else {
        return Ok(false);
    };
    let Some(bound) = iterator_argument::named_bound(&definition.value, &parameter, None) else {
        return Ok(false);
    };
    if !is_iterator_bound(sema, &bound) {
        return Ok(false);
    }
    Ok(primitive_iterator_item(sema, &bound))
}

fn is_iterator_bound(sema: &Sema<'_>, bound: &ast::TypeBound) -> bool {
    if bound.for_binder().is_some()
        || bound.question_mark_token().is_some()
        || bound.const_token().is_some()
        || bound.tilde_token().is_some()
        || bound.async_token().is_some()
    {
        return false;
    }
    let Some(ast::Type::PathType(trait_type)) = bound.ty() else {
        return false;
    };
    let Some(path) = trait_type.path() else {
        return false;
    };
    let Some(PathResolution::Def(ModuleDef::Trait(resolved))) = sema.resolve_path(&path) else {
        return false;
    };
    definition::builtin_path(sema.db, ModuleDef::Trait(resolved)).as_deref()
        == Some("iter::traits::iterator::Iterator")
}

fn primitive_iterator_item(sema: &Sema<'_>, bound: &ast::TypeBound) -> bool {
    let Some(ast::Type::PathType(trait_type)) = bound.ty() else {
        return false;
    };
    let Some(arguments) = trait_type
        .path()
        .and_then(|path| path.segment())
        .and_then(|segment| segment.generic_arg_list())
    else {
        return false;
    };
    let mut arguments = arguments.generic_args();
    let Some(ast::GenericArg::AssocTypeArg(item)) = arguments.next() else {
        return false;
    };
    item.name_ref().is_some_and(|name| name.text() == "Item")
        && item.eq_token().is_some()
        && item
            .ty()
            .and_then(|ty| sema.resolve_type(&ty))
            .is_some_and(|ty| ty.is_int_or_uint())
        && arguments.next().is_none()
}
