//! Confirm standard slice byte iteration and an independent byte equality needle.
use crate::{answer::node, definition};
use ra_ap_hir::Type;
use ra_ap_syntax::{AstNode, SourceFile, ast, ast::HasArgList};
use whippy_evidence::{Answer, Reason, Span};

use crate::iterator_maps::Sema;

pub fn of(sema: &Sema<'_>, source: &SourceFile, span: Span) -> Result<Answer, Reason> {
    let count = node::<ast::MethodCallExpr>(source, span).ok_or(Reason::NoNode)?;
    if count.name_ref().ok_or(Reason::NoNode)?.text() != "count"
        || count.arg_list().ok_or(Reason::NoNode)?.args().next().is_some()
    {
        return Ok(Answer::Holds(false));
    }
    let filter = match count.receiver().ok_or(Reason::NoNode)? {
        ast::Expr::MethodCallExpr(filter) => filter,
        _ => return Ok(Answer::Holds(false)),
    };
    if filter.name_ref().ok_or(Reason::NoNode)?.text() != "filter"
        || !standard_iterator_method(sema, &filter)?
    {
        return Ok(Answer::Holds(false));
    }
    let mut args = filter.arg_list().ok_or(Reason::NoNode)?.args();
    let predicate = args.next().ok_or(Reason::NoNode)?;
    if args.next().is_some() {
        return Ok(Answer::Holds(false));
    }
    let ast::Expr::ClosureExpr(closure) = predicate else {
        return Ok(Answer::Holds(false));
    };
    let params = closure.param_list().ok_or(Reason::NoNode)?.params().collect::<Vec<_>>();
    let [parameter] = params.as_slice() else {
        return Ok(Answer::Holds(false));
    };
    let pattern = parameter.pat().ok_or(Reason::NoNode)?;
    let Some(binding) = peel_binding(pattern) else {
        return Ok(Answer::Holds(false));
    };
    let local = sema.to_def(&binding).ok_or(Reason::Unresolved)?;
    let body = closure.body().ok_or(Reason::NoNode)?;
    let ast::Expr::BinExpr(binary) = body else {
        return Ok(Answer::Holds(false));
    };
    if binary.op_token().ok_or(Reason::NoNode)?.text() != "==" {
        return Ok(Answer::Holds(false));
    }
    let left = binary.lhs().ok_or(Reason::NoNode)?;
    let right = binary.rhs().ok_or(Reason::NoNode)?;
    let (needle, item) = if refers_to(sema, left.clone(), local)? {
        (right, left)
    } else if refers_to(sema, right.clone(), local)? {
        (left, right)
    } else {
        return Ok(Answer::Holds(false));
    };
    let item_type = sema
        .type_of_expr(&item)
        .ok_or(Reason::UnknownType)?
        .original
        .strip_references();
    if !is_u8(&item_type) {
        return Ok(Answer::Holds(false));
    }
    let needle_type = sema
        .type_of_expr(&needle)
        .ok_or(Reason::UnknownType)?
        .original
        .strip_references();
    if !is_u8(&needle_type) || local_used(sema, &needle, local)? {
        return Ok(Answer::Holds(false));
    }
    let receiver = filter.receiver().ok_or(Reason::NoNode)?;
    let ast::Expr::MethodCallExpr(iter) = receiver else {
        return Ok(Answer::Holds(false));
    };
    if iter.name_ref().ok_or(Reason::NoNode)?.text() != "iter"
        || iter.arg_list().ok_or(Reason::NoNode)?.args().next().is_some()
        || !slice_iter(sema, &iter)?
    {
        return Ok(Answer::Holds(false));
    }
    let iterator = sema
        .type_of_expr(&ast::Expr::MethodCallExpr(iter))
        .ok_or(Reason::UnknownType)?
        .original;
    let item_type = iterator
        .iterator_item(sema.db)
        .ok_or(Reason::UnknownType)?
        .strip_references();
    Ok(Answer::Holds(is_u8(&item_type)))
}

fn standard_iterator_method(sema: &Sema<'_>, call: &ast::MethodCallExpr) -> Result<bool, Reason> {
    let method = sema.resolve_method_call(call).ok_or(Reason::Unresolved)?;
    Ok(definition::builtin_trait_method(
        sema.db,
        method,
        "iter::traits::iterator::Iterator",
    ))
}

fn slice_iter(sema: &Sema<'_>, call: &ast::MethodCallExpr) -> Result<bool, Reason> {
    let method = sema.resolve_method_call(call).ok_or(Reason::Unresolved)?;
    let receiver = call.receiver().ok_or(Reason::NoNode)?;
    let receiver_type = sema.type_of_expr(&receiver).ok_or(Reason::UnknownType)?.original;
    Ok(method.name(sema.db).as_str() == "iter"
        && method.module(sema.db).krate(sema.db).is_builtin(sema.db)
        && receiver_type.strip_references().as_slice().is_some())
}

fn is_u8(ty: &Type<'_>) -> bool {
    ty.as_builtin()
        .is_some_and(|builtin| builtin.name().as_str() == "u8")
}

fn peel_binding(mut pattern: ast::Pat) -> Option<ast::IdentPat> {
    loop {
        pattern = match pattern {
            ast::Pat::RefPat(reference) => reference.pat()?,
            ast::Pat::IdentPat(binding) if binding.ref_token().is_some() => {
                ast::Pat::IdentPat(binding)
            },
            ast::Pat::IdentPat(binding) if binding.pat().is_none() => return Some(binding),
            _ => return None,
        };
        if let ast::Pat::IdentPat(binding) = &pattern {
            if binding.pat().is_none() {
                return Some(binding.clone());
            }
            return None;
        }
    }
}

fn refers_to(
    sema: &Sema<'_>,
    mut expression: ast::Expr,
    local: ra_ap_hir::Local,
) -> Result<bool, Reason> {
    loop {
        expression = match expression {
            ast::Expr::ParenExpr(paren) => paren.expr().ok_or(Reason::NoNode)?,
            ast::Expr::PrefixExpr(prefix) if prefix.op_token().is_some_and(|op| op.text() == "*") => {
                prefix.expr().ok_or(Reason::NoNode)?
            },
            _ => break,
        };
    }
    let ast::Expr::PathExpr(path) = expression else {
        return Ok(false);
    };
    Ok(sema.to_def(&path).is_some_and(|found| found == local))
}

fn local_used(
    sema: &Sema<'_>,
    expression: &ast::Expr,
    local: ra_ap_hir::Local,
) -> Result<bool, Reason> {
    for path in expression.syntax().descendants().filter_map(ast::PathExpr::cast) {
        if sema.to_def(&path).is_some_and(|found| found == local) {
            return Ok(true);
        }
    }
    Ok(false)
}
