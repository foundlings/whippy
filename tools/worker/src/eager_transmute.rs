//! Check the guarded place and whether the destination excludes input values.
use crate::{extraction::Sema, pointers::ungroup};
use ra_ap_hir::{ModuleDef, Type};
use ra_ap_syntax::{AstNode, ast, ast::HasArgList};
use whippy_evidence::Reason;

fn same_place(sema: &Sema<'_>, left: ast::Expr, right: ast::Expr) -> Result<bool, Reason> {
    use ast::Expr;
    match (ungroup(left), ungroup(right)) {
        (Some(a @ Expr::PathExpr(_)), Some(b @ Expr::PathExpr(_))) => {
            let local = crate::iterator_maps::local_of(sema, &a)?;
            Ok(local.is_some() && local == crate::iterator_maps::local_of(sema, &b)?)
        },
        (Some(Expr::FieldExpr(a)), Some(Expr::FieldExpr(b))) => {
            Ok(a.name_ref().ok_or(Reason::NoNode)?.text()
                == b.name_ref().ok_or(Reason::NoNode)?.text()
                && same_place(
                    sema,
                    a.expr().ok_or(Reason::NoNode)?,
                    b.expr().ok_or(Reason::NoNode)?,
                )?)
        },
        (Some(Expr::IndexExpr(a)), Some(Expr::IndexExpr(b))) => {
            let ai = a.index().ok_or(Reason::NoNode)?;
            let bi = b.index().ok_or(Reason::NoNode)?;
            let equal = match (&ai, &bi) {
                (Expr::Literal(l), Expr::Literal(r)) => l.syntax().text() == r.syntax().text(),
                _ => same_place(sema, ai, bi)?,
            };
            Ok(equal
                && same_place(
                    sema,
                    a.base().ok_or(Reason::NoNode)?,
                    b.base().ok_or(Reason::NoNode)?,
                )?)
        },
        _ => Ok(false),
    }
}

fn guarded(sema: &Sema<'_>, value: &ast::Expr, condition: ast::Expr) -> Result<bool, Reason> {
    #[expect(
        clippy::wildcard_enum_match_arm,
        reason = "Other conditions use the general place comparison"
    )]
    match ungroup(condition).ok_or(Reason::NoNode)? {
        ast::Expr::BinExpr(binary) => {
            Ok(guarded(sema, value, binary.lhs().ok_or(Reason::NoNode)?)?
                || guarded(sema, value, binary.rhs().ok_or(Reason::NoNode)?)?)
        },
        ast::Expr::MethodCallExpr(call)
            if call
                .name_ref()
                .is_some_and(|name| name.text() == "contains") =>
        {
            let recv = call.receiver().ok_or(Reason::NoNode)?;
            let ty = sema
                .type_of_expr(&recv)
                .ok_or(Reason::UnknownType)?
                .original;
            if !matches!(ungroup(recv), Some(ast::Expr::RangeExpr(_)))
                && !ty.strip_references().as_adt().is_some_and(|adt| {
                    crate::definition::builtin_path(sema.db, ModuleDef::Adt(adt))
                        .is_some_and(|path| path.starts_with("ops::range::Range"))
                })
            {
                return Ok(false);
            }
            let mut arg = call
                .arg_list()
                .and_then(|list| list.args().next())
                .ok_or(Reason::NoNode)?;
            while let ast::Expr::RefExpr(reference) = arg {
                arg = reference.expr().ok_or(Reason::NoNode)?;
            }
            same_place(sema, value.clone(), arg)
        },
        expr => same_place(sema, value.clone(), expr),
    }
}

fn condition(call: &ast::CallExpr) -> Option<ast::Expr> {
    let mut expr = ast::Expr::CallExpr(call.clone());
    loop {
        let parent = expr.syntax().parent()?;
        if let Some(args) = ast::ArgList::cast(parent.clone()) {
            let method = ast::MethodCallExpr::cast(args.syntax().parent()?)?;
            return (method.name_ref()?.text() == "then_some" && args.args().count() == 1)
                .then(|| method.receiver())
                .flatten();
        }
        if let Some(group) = ast::ParenExpr::cast(parent.clone()) {
            expr = group.into();
        } else {
            let statements = ast::StmtList::cast(parent)?;
            if statements.tail_expr()? != expr {
                return None;
            }
            expr = ast::BlockExpr::cast(statements.syntax().parent()?)?.into();
        }
    }
}

pub(super) fn check(
    sema: &Sema<'_>,
    call: &ast::CallExpr,
    value: &ast::Expr,
    input: &Type<'_>,
    output: &Type<'_>,
) -> Result<bool, Reason> {
    let Some(test) = condition(call) else {
        return Ok(false);
    };
    if !sema
        .type_of_expr(&test)
        .ok_or(Reason::UnknownType)?
        .original
        .is_bool()
        || !guarded(sema, value, test)?
    {
        return Ok(false);
    }
    let from = input
        .layout(sema.db)
        .map_err(|_layout| Reason::UnknownLayout)?;
    let to = output
        .layout(sema.db)
        .map_err(|_layout| Reason::UnknownLayout)?;
    if from.size() != to.size() || to.niches().is_none() {
        return Ok(false);
    }
    if from.niches() == Some(1) && to.niches() == Some(1) && input != output {
        return Ok(excludes_zero(sema, input)? != excludes_zero(sema, output)?);
    }
    Ok(to.niches() > from.niches())
}

// Layout::niches exposes the count but not the location. A single excluded
// value can differ between NonZero and a range wrapper that admits zero.
fn excludes_zero(sema: &Sema<'_>, ty: &Type<'_>) -> Result<bool, Reason> {
    use ast::RangeItem;
    let adt = ty.as_adt().ok_or(Reason::UnknownLayout)?;
    if crate::definition::builtin_path(sema.db, ModuleDef::Adt(adt)).as_deref()
        == Some("num::nonzero::NonZero")
    {
        return Ok(true);
    }
    let ra_ap_hir::Adt::Struct(definition) = adt else {
        return Err(Reason::UnknownLayout);
    };
    let ast::FieldList::TupleFieldList(list) = sema
        .source(definition)
        .and_then(|src| src.value.field_list())
        .ok_or(Reason::UnknownLayout)?
    else {
        return Err(Reason::UnknownLayout);
    };
    let mut fields = list.fields();
    let ty = fields
        .next()
        .and_then(|field| field.ty())
        .ok_or(Reason::NoNode)?;
    if fields.next().is_some() {
        return Err(Reason::UnknownLayout);
    }
    #[expect(
        clippy::wildcard_enum_match_arm,
        reason = "Unsupported types have no known transmute validity pattern"
    )]
    let pattern = match ty {
        ast::Type::PatternType(pattern) => pattern,
        ast::Type::MacroType(mac) => {
            let call = mac.macro_call().ok_or(Reason::NoNode)?;
            let item = sema.resolve_macro_call(&call).ok_or(Reason::Unresolved)?;
            if !item.module(sema.db).krate(sema.db).is_builtin(sema.db)
                || item.name(sema.db).as_str() != "pattern_type"
            {
                return Err(Reason::UnknownLayout);
            }
            sema.expand_macro_call(&call)
                .and_then(|expanded| ast::PatternType::cast(expanded.value))
                .ok_or(Reason::UnknownLayout)?
        },
        _ => return Err(Reason::UnknownLayout),
    };
    let ast::Pat::RangePat(range) = pattern.pat().ok_or(Reason::NoNode)? else {
        return Err(Reason::UnknownLayout);
    };
    let start = range.start().ok_or(Reason::UnknownLayout)?;
    let token = start.syntax().first_token().ok_or(Reason::NoNode)?;
    use ra_ap_syntax::AstToken;
    let literal = ast::IntNumber::cast(token).ok_or(Reason::InvalidLiteral)?;
    Ok(literal.value().map_err(|_parse| Reason::InvalidLiteral)? != 0)
}
