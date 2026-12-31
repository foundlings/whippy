//! Compare a written count against a proven standard iterator length.
use crate::iterator_maps::{Container, Sema, argument, bare, canonical_type, local_of, resolved_type};
use ra_ap_syntax::{Edition, ast};
use whippy_evidence::{Answer, Reason};

fn literal(expr: ast::Expr) -> Result<Option<u128>, Reason> {
    if let ast::Expr::Literal(value) = expr
        && let ast::LiteralKind::IntNumber(n) = value.kind()
    {
        return n.value().map(Some).map_err(|_parse| Reason::InvalidLiteral);
    }
    Ok(None)
}

fn count(sema: &Sema<'_>, mut expr: ast::Expr) -> Result<Option<u128>, Reason> {
    for _ in 0u8..16 {
        let Some(local) = local_of(sema, &expr)? else {
            return literal(expr);
        };
        let Some(init) = crate::constant::initializer(sema, local) else {
            return Ok(None);
        };
        expr = bare(init)?;
    }
    Ok(None)
}

fn vector_length(
    sema: &Sema<'_>,
    source: ast::Expr,
    recovery: Recovery,
) -> Result<Option<u128>, Reason> {
    let ast::Expr::MacroExpr(expr) = source else {
        return Ok(None);
    };
    let call = expr.macro_call().ok_or(Reason::NoNode)?;
    let resolved = sema.resolve_macro_call(&call).ok_or(Reason::Unresolved)?;
    let visible = crate::macro_scope::visible(sema, &call, resolved).ok_or(Reason::Unresolved)?;
    if matches!(recovery, Recovery::Required) && visible == resolved {
        return Err(Reason::Unresolved);
    }
    if !visible.module(sema.db).krate(sema.db).is_builtin(sema.db)
        || visible.name(sema.db).as_str() != "vec"
    {
        return Ok(None);
    }
    let tree = call.token_tree().ok_or(Reason::NoNode)?;
    let parsed = ast::Expr::parse(&tree.to_string(), Edition::CURRENT);
    if !parsed.errors().is_empty() {
        return Ok(None);
    }
    let ast::Expr::ArrayExpr(array) = parsed.tree() else {
        return Ok(None);
    };
    match array.kind() {
        ast::ArrayExprKind::ElementList(items) => Ok(Some(
            u128::try_from(items.count()).map_err(|_overflow| Reason::UnknownType)?,
        )),
        ast::ArrayExprKind::Repeat { repeat, .. } => literal(repeat.ok_or(Reason::NoNode)?),
    }
}

fn length(sema: &Sema<'_>, iter: ast::Expr) -> Result<Option<u128>, Reason> {
    let ty = resolved_type(sema, &iter)?;
    if canonical_type(sema, &ty, "iter::sources::empty::Empty") {
        return Ok(Some(0));
    }
    if canonical_type(sema, &ty, "iter::sources::once::Once") {
        return Ok(Some(1));
    }
    if !canonical_type(sema, &ty, "slice::iter::Iter") {
        return Ok(None);
    }
    let ast::Expr::MethodCallExpr(method) = iter else {
        return Ok(None);
    };
    let source = bare(method.receiver().ok_or(Reason::NoNode)?)?;
    if let Some((_, len)) = resolved_type(sema, &source)?
        .strip_references()
        .as_array(sema.db)
    {
        return Ok(Some(
            u128::try_from(len).map_err(|_overflow| Reason::UnknownType)?,
        ));
    }
    vector_length(sema, source, Recovery::Optional)
}

pub(crate) fn check(
    sema: &Sema<'_>,
    call: &ast::MethodCallExpr,
    owner: Option<Container>,
) -> Result<Answer, Reason> {
    if owner != Some(Container::Iterator) {
        return Ok(Answer::Holds(false));
    }
    let Some(n) = count(sema, argument(call)?)? else {
        return Ok(Answer::Holds(false));
    };
    let iter = bare(call.receiver().ok_or(Reason::NoNode)?)?;
    Ok(Answer::Holds(
        length(sema, iter)?.is_some_and(|len| n > len),
    ))
}

#[derive(Clone, Copy)]
enum Recovery {
    Required,
    Optional,
}

// A later block-local macro can hide the prelude definition from inference.
// Require textual scope to prove the original standard macro before recovering.
pub(crate) fn recovered_vector(
    sema: &Sema<'_>,
    call: &ast::MethodCallExpr,
) -> Result<Answer, Reason> {
    let ast::Expr::MethodCallExpr(iter) = bare(call.receiver().ok_or(Reason::NoNode)?)? else {
        return Err(Reason::Unresolved);
    };
    if iter.name_ref().is_none_or(|name| name.text() != "iter") {
        return Err(Reason::Unresolved);
    }
    let source = bare(iter.receiver().ok_or(Reason::NoNode)?)?;
    let len = vector_length(sema, source, Recovery::Required)?.ok_or(Reason::Unresolved)?;
    Ok(Answer::Holds(
        count(sema, argument(call)?)?.is_some_and(|n| n > len),
    ))
}
