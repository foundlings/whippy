//! Check the exact standard collection shape behind iter clone/copy collection.
use crate::{
    answer::node,
    definition::{builtin_path, builtin_trait_method},
};
use ra_ap_hir::{ModuleDef, Semantics};
use ra_ap_ide_db::RootDatabase;
use ra_ap_syntax::{SourceFile, ast, ast::HasArgList};
use whippy_evidence::{Answer, Reason, Span};

type Sema<'db> = Semantics<'db, RootDatabase>;

const ITERATOR: &str = "iter::traits::iterator::Iterator";

fn item_type<'db>(
    sema: &Sema<'db>,
    ty: &ra_ap_hir::Type<'db>,
) -> Result<Option<ra_ap_hir::Type<'db>>, Reason> {
    let ty = ty.strip_references();
    if ty.is_unknown() {
        return Err(Reason::UnknownType);
    }
    if let Some(element) = ty.as_slice() {
        return Ok(Some(element));
    }
    if let Some((element, _)) = ty.as_array(sema.db) {
        return Ok(Some(element));
    }
    let Some(adt) = ty.as_adt() else {
        return Ok(None);
    };
    if builtin_path(sema.db, ModuleDef::Adt(adt)).as_deref() != Some("vec::Vec") {
        return Ok(None);
    }
    Ok(Some(ty.type_arguments().next().ok_or(Reason::UnknownType)?))
}

fn standard_iterator_call(sema: &Sema<'_>, call: &ast::MethodCallExpr) -> Result<bool, Reason> {
    let function = sema.resolve_method_call(call).ok_or(Reason::Unresolved)?;
    Ok(builtin_trait_method(sema.db, function, ITERATOR))
}

pub fn of(sema: &Sema<'_>, source: &SourceFile, span: Span) -> Result<Answer, Reason> {
    let collect = node::<ast::MethodCallExpr>(source, span).ok_or(Reason::NoNode)?;
    let Some(ast::Expr::MethodCallExpr(clone_or_copy)) = collect.receiver() else {
        return Ok(Answer::Holds(false));
    };
    let Some(ast::Expr::MethodCallExpr(iter)) = clone_or_copy.receiver() else {
        return Ok(Answer::Holds(false));
    };
    if !collect
        .name_ref()
        .is_some_and(|name| name.text() == "collect")
        || !clone_or_copy
            .name_ref()
            .is_some_and(|name| matches!(name.text(), "cloned" | "copied"))
        || !iter.name_ref().is_some_and(|name| name.text() == "iter")
        || collect
            .arg_list()
            .is_none_or(|args| args.args().next().is_some())
        || clone_or_copy
            .arg_list()
            .is_none_or(|args| args.args().next().is_some())
        || iter
            .arg_list()
            .is_none_or(|args| args.args().next().is_some())
    {
        return Ok(Answer::Holds(false));
    }
    let iter_function = sema.resolve_method_call(&iter).ok_or(Reason::Unresolved)?;
    if iter_function.name(sema.db).as_str() != "iter"
        || !iter_function
            .module(sema.db)
            .krate(sema.db)
            .is_builtin(sema.db)
    {
        return Ok(Answer::Holds(false));
    }
    if !standard_iterator_call(sema, &collect)? || !standard_iterator_call(sema, &clone_or_copy)? {
        return Ok(Answer::Holds(false));
    }
    let source_expr = iter.receiver().ok_or(Reason::NoNode)?;
    let source_type = sema
        .type_of_expr(&source_expr)
        .ok_or(Reason::UnknownType)?
        .original;
    let Some(source_item) = item_type(sema, &source_type)? else {
        return Ok(Answer::Holds(false));
    };
    let result_type = sema
        .type_of_expr(&ast::Expr::MethodCallExpr(collect.clone()))
        .ok_or(Reason::UnknownType)?
        .original
        .strip_references();
    if result_type.is_unknown() {
        return Err(Reason::UnknownType);
    }
    let Some(result_adt) = result_type.as_adt() else {
        return Ok(Answer::Holds(false));
    };
    if builtin_path(sema.db, ModuleDef::Adt(result_adt)).as_deref() != Some("vec::Vec") {
        return Ok(Answer::Holds(false));
    }
    let result_item = result_type
        .type_arguments()
        .next()
        .ok_or(Reason::UnknownType)?;
    Ok(Answer::Holds(source_item == result_item))
}
