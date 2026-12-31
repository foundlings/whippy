//! Resolve direct supertraits at the arguments written in an opaque bound.
use crate::{answer::node, extraction::Sema, iterator_argument::single_name};
use ra_ap_hir::{AssocItem, Trait};
use ra_ap_syntax::{
    AstNode, SourceFile,
    ast::{self, HasGenericArgs, HasGenericParams, HasName, HasTypeBounds},
};
use whippy_evidence::{Answer, Reason, Span};

struct Bound {
    item: Trait,
    args: Vec<ast::Type>,
    constraints: Vec<ast::NameRef>,
}

fn resolve(
    sema: &Sema<'_>,
    bound: &ast::TypeBound,
    declaration: bool,
) -> Result<Option<Bound>, Reason> {
    if bound.for_binder().is_some()
        || bound.question_mark_token().is_some()
        || (!declaration && bound.const_token().is_some())
        || bound.tilde_token().is_some()
        || bound.async_token().is_some()
    {
        return Ok(None);
    }
    let Some(ast::Type::PathType(ty)) = bound.ty() else {
        return Ok(None);
    };
    let path = ty.path().ok_or(Reason::NoNode)?;
    let item = sema.resolve_trait(&path).ok_or(Reason::Unresolved)?;
    let segment = path.segment().ok_or(Reason::NoNode)?;
    if segment.parenthesized_arg_list().is_some() {
        return Ok(None);
    }
    let mut args = Vec::new();
    let mut constraints = Vec::new();
    if let Some(list) = segment.generic_arg_list() {
        for arg in list.generic_args() {
            match arg {
                ast::GenericArg::TypeArg(arg) => args.push(arg.ty().ok_or(Reason::NoNode)?),
                ast::GenericArg::AssocTypeArg(arg) => {
                    constraints.push(arg.name_ref().ok_or(Reason::NoNode)?)
                },
                ast::GenericArg::LifetimeArg(_) | ast::GenericArg::ConstArg(_) => return Ok(None),
            }
        }
    }
    Ok(Some(Bound {
        item,
        args,
        constraints,
    }))
}

fn parameters(sema: &Sema<'_>, item: Trait) -> Result<Vec<ast::TypeParam>, Reason> {
    let source = sema.source(item).ok_or(Reason::Unresolved)?.value;
    let Some(list) = source.generic_param_list() else {
        return Ok(Vec::new());
    };
    list.generic_params()
        .map(|param| match param {
            ast::GenericParam::TypeParam(param) => Ok(param),
            ast::GenericParam::ConstParam(_) | ast::GenericParam::LifetimeParam(_) => {
                Err(Reason::UnknownType)
            },
        })
        .collect()
}

fn argument(params: &[ast::TypeParam], args: &[ast::Type], index: usize) -> Option<ast::Type> {
    args.get(index)
        .cloned()
        .or_else(|| params.get(index)?.default_type())
}

fn matches_args(
    sema: &Sema<'_>,
    child: &Bound,
    parent: &Bound,
    declared: &Bound,
) -> Result<bool, Reason> {
    let params = parameters(sema, parent.item)?;
    let child_params = parameters(sema, child.item)?;
    if parent.args.len() > params.len()
        || declared.args.len() > params.len()
        || child.args.len() > child_params.len()
    {
        return Ok(false);
    }
    for index in 0..params.len() {
        let actual = argument(&params, &parent.args, index).ok_or(Reason::UnknownType)?;
        let mut expected = argument(&params, &declared.args, index).ok_or(Reason::UnknownType)?;
        if index < declared.args.len()
            && let Some(name) = single_name(&expected)
            && let Some(position) = child_params
                .iter()
                .position(|param| param.name().is_some_and(|n| n.text() == name.text()))
        {
            expected = argument(&child_params, &child.args, position).ok_or(Reason::UnknownType)?;
        }
        let is_self = |ty: &ast::Type| single_name(ty).is_some_and(|n| n.text() == "Self");
        if is_self(&expected) || is_self(&actual) {
            if !(is_self(&expected) && is_self(&actual) && parent.args.get(index).is_none()) {
                return Ok(false);
            }
            continue;
        }
        let concrete = |ty: &ast::Type| {
            sema.resolve_type(ty)
                .filter(|ty| !ty.contains_unknown())
                .ok_or(Reason::UnknownType)
        };
        if concrete(&actual)? != concrete(&expected)? {
            return Ok(false);
        }
    }
    Ok(true)
}

fn implies(sema: &Sema<'_>, child: &Bound, parent: &Bound) -> Result<bool, Reason> {
    if !child
        .item
        .direct_supertraits(sema.db)
        .contains(&parent.item)
    {
        return Ok(false);
    }
    if !parent.constraints.is_empty() {
        for item in child.item.items(sema.db) {
            if let AssocItem::TypeAlias(alias) = item {
                let name = alias.name(sema.db);
                if parent
                    .constraints
                    .iter()
                    .any(|constraint| name.as_str() == constraint.text())
                {
                    return Ok(false);
                }
            }
        }
    }
    let child_source = sema.source(child.item).ok_or(Reason::Unresolved)?.value;
    let Some(list) = child_source.type_bound_list() else {
        return Ok(false);
    };
    for bound in list.bounds() {
        if let Some(declared) = resolve(sema, &bound, true)?
            && declared.item == parent.item
            && matches_args(sema, child, parent, &declared)?
        {
            return Ok(true);
        }
    }
    Ok(false)
}

pub(crate) fn of(sema: &Sema<'_>, source: &SourceFile, span: Span) -> Result<Answer, Reason> {
    let target = node::<ast::TypeBound>(source, span).ok_or(Reason::NoNode)?;
    let Some(parent) = resolve(sema, &target, false)? else {
        return Ok(Answer::Spans(Vec::new()));
    };
    let list = target
        .syntax()
        .parent()
        .and_then(ast::TypeBoundList::cast)
        .ok_or(Reason::NoNode)?;
    for other in list.bounds() {
        if other == target {
            continue;
        }
        if let Some(child) = resolve(sema, &other, false)?
            && implies(sema, &child, &parent)?
        {
            let range = other.syntax().text_range();
            return Ok(Answer::Spans(vec![Span {
                start: range.start().into(),
                end: range.end().into(),
            }]));
        }
    }
    Ok(Answer::Spans(Vec::new()))
}
