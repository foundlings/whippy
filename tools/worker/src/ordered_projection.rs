//! Cross-type comparisons are only monotone here when the implementation
//! delegates directly to one field without overriding the ordering methods.
use crate::{
    answer::node,
    definition::builtin_path,
    iterator_maps::{Sema, resolved_type, argument},
};
use ra_ap_hir::{Adt, AssocItem, Impl, ModuleDef};
use ra_ap_syntax::{
    SourceFile,
    ast::{self, Expr, HasName},
};
use whippy_evidence::{Answer, Reason, Span};

fn named(expr: &Expr, name: &str) -> bool {
    matches!(expr,Expr::PathExpr(path) if path.path().and_then(|p|p.as_single_name_ref()).is_some_and(|n|n.text()==name))
}

fn projected(expr: &Expr, name: &str, field: &str) -> bool {
    matches!(expr,Expr::FieldExpr(access) if access.expr().is_some_and(|base|named(&base,name)) && access.name_ref().is_some_and(|n|n.text()==field))
}

fn delegates(
    sema: &Sema<'_>,
    implementation: Impl,
    field: &str,
    reversed: bool,
) -> Result<bool, Reason> {
    let db = sema.db;
    let items = implementation.items(db);
    let [AssocItem::Function(method)] = items.as_slice() else {
        return Ok(false);
    };
    if method.name(db).as_str() != "partial_cmp" {
        return Ok(false);
    }
    let source = sema.source(*method).ok_or(Reason::Unresolved)?;
    if source.file_id.is_macro() {
        return Ok(false);
    }
    let Some(ast::Pat::IdentPat(param)) = source
        .value
        .param_list()
        .and_then(|list| list.params().next()?.pat())
    else {
        return Ok(false);
    };
    let name = param.name().ok_or(Reason::NoNode)?;
    let body = source
        .value
        .body()
        .and_then(|b| b.stmt_list())
        .ok_or(Reason::NoNode)?;
    if body.statements().next().is_some() {
        return Ok(false);
    }
    let Some(Expr::MethodCallExpr(call)) = body.tail_expr() else {
        return Ok(false);
    };
    if call.name_ref().is_none_or(|n| n.text() != "partial_cmp") {
        return Ok(false);
    }
    let receiver = call.receiver().ok_or(Reason::NoNode)?;
    let arg = argument(&call)?;
    Ok(if reversed {
        named(&receiver, "self")
            && matches!(arg,Expr::RefExpr(r) if r.expr().is_some_and(|e|projected(&e,&name.text(),field)))
    } else {
        projected(&receiver, "self", field) && named(&arg, &name.text())
    })
}

pub(crate) fn of(
    sema: &Sema<'_>,
    source: &SourceFile,
    subject: Span,
    bound: Span,
) -> Result<Answer, Reason> {
    let read = |span| resolved_type(sema, &node::<Expr>(source, span).ok_or(Reason::NoNode)?);
    let value = read(subject)?;
    let limit = read(bound)?;
    if value == limit {
        return Ok(Answer::Holds(true));
    }
    if !matches!(value.as_adt(), Some(Adt::Struct(_))) || limit.as_builtin().is_none() {
        return Ok(Answer::Holds(false));
    }
    let db = sema.db;
    let fields = value.fields(db);
    let [(field, ty)] = fields.as_slice() else {
        return Ok(Answer::Holds(false));
    };
    if *ty != limit {
        return Ok(Answer::Holds(false));
    }
    let reversed = bound.start < subject.start;
    let (lhs, rhs) = if reversed {
        (limit, value)
    } else {
        (value, limit)
    };
    for implementation in Impl::all_for_type(db, lhs.clone()) {
        if let Some(t) = implementation.trait_ref(db)
            && builtin_path(db, ModuleDef::Trait(t.trait_())).as_deref() == Some("cmp::PartialOrd")
            && t.self_ty() == lhs
            && t.get_type_argument(1).as_ref() == Some(&rhs)
        {
            return delegates(sema, implementation, field.name(db).as_str(), reversed)
                .map(Answer::Holds);
        }
    }
    Err(Reason::Unresolved)
}
