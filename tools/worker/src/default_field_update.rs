//! Check whether a struct update is legal at the written initializer.
use crate::{
    answer::node,
    definition::{builtin_path, builtin_trait_method},
    iterator_maps::{Sema, resolved_type},
};
use ra_ap_hir::{Adt, HasAttrs, HasVisibility, Impl, ModuleDef, PathResolution};
use ra_ap_syntax::{AstNode, SourceFile, ast};
use whippy_evidence::{Answer, Reason, Span};

pub(crate) fn of(sema: &Sema<'_>, source: &SourceFile, span: Span) -> Result<Answer, Reason> {
    let call = node::<ast::CallExpr>(source, span).ok_or(Reason::NoNode)?;
    let Some(ast::Expr::PathExpr(callee)) = call.expr() else {
        return Ok(Answer::Holds(false));
    };
    let path = callee.path().ok_or(Reason::NoNode)?;
    let PathResolution::Def(ModuleDef::Function(function)) =
        sema.resolve_path(&path).ok_or(Reason::Unresolved)?
    else {
        return Ok(Answer::Holds(false));
    };
    let db = sema.db;
    if !builtin_trait_method(db, function, "default::Default") {
        return Ok(Answer::Holds(false));
    }
    let scope = sema.scope(call.syntax()).ok_or(Reason::Unresolved)?;
    let ty = resolved_type(sema, &ast::Expr::CallExpr(call))?;
    let Some(Adt::Struct(item)) = ty.as_adt() else {
        return Ok(Answer::Holds(false));
    };
    if item.attrs(db).is_non_exhaustive() && item.module(db).krate(db) != scope.krate() {
        return Ok(Answer::Holds(false));
    }
    let fields = ty.fields(db);
    if fields.len() != item.fields(db).len()
        || fields
            .iter()
            .any(|(field, _)| !field.is_visible_from(db, scope.module()))
    {
        return Ok(Answer::Holds(false));
    }
    // An owned field may need drop glue without the struct implementing Drop.
    if fields.iter().any(|(_, field)| !field.is_copy(db))
        && Impl::all_for_type(db, ty)
            .into_iter()
            .any(|implementation| {
                implementation
                    .trait_(db)
                    .and_then(|t| builtin_path(db, ModuleDef::Trait(t)))
                    .as_deref()
                    == Some("ops::drop::Drop")
            })
    {
        return Ok(Answer::Holds(false));
    }
    Ok(Answer::Holds(true))
}
