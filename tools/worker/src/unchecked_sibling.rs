//! Resolve local inherent `_unchecked` siblings for a directly written call.
use ra_ap_hir::{
    AsAssocItem, AssocItem, AssocItemContainer, Function, GenericDef, HasVisibility, HirFileId,
    ModuleDef, Semantics,
};
use ra_ap_ide_db::RootDatabase;
use ra_ap_syntax::{AstNode, SourceFile, ast, ast::HasName};
use whippy_evidence::{Answer, Reason, Span};

use crate::{answer::node, extraction::typed_container};

type Sema<'db> = Semantics<'db, RootDatabase>;

fn function(sema: &Sema<'_>, expression: ast::Expr) -> Option<Function> {
    match expression {
        ast::Expr::MethodCallExpr(call) => sema.resolve_method_call(&call),
        ast::Expr::CallExpr(call) => {
            let ast::Expr::PathExpr(path) = call.expr()? else {
                return None;
            };
            match sema.resolve_path(&path.path()?)? {
                ra_ap_hir::PathResolution::Def(ModuleDef::Function(function)) => Some(function),
                _ => None,
            }
        },
        _ => None,
    }
}

fn abi(function: &ast::Fn) -> String {
    function.abi().map_or_else(
        || "Rust".to_owned(),
        |abi| {
            abi.string_token().map_or_else(
                || "C".to_owned(),
                |token| token.text().trim_matches('"').to_owned(),
            )
        },
    )
}

fn binding(parameter: ast::Param) -> Option<(String, bool, bool)> {
    let ast::Pat::IdentPat(pattern) = parameter.pat()? else {
        return None;
    };
    if pattern.pat().is_some() {
        return None;
    }
    Some((
        pattern.name()?.text().to_string(),
        pattern.ref_token().is_some(),
        pattern.mut_token().is_some(),
    ))
}

fn written_signatures(sema: &Sema<'_>, checked: Function, unchecked: Function) -> Option<bool> {
    let checked = sema.source(checked)?;
    let unchecked = sema.source(unchecked)?;
    if !matches!(checked.file_id, HirFileId::FileId(_))
        || !matches!(unchecked.file_id, HirFileId::FileId(_))
        || abi(&checked.value) != abi(&unchecked.value)
    {
        return Some(false);
    }
    let left = checked.value.param_list()?;
    let right = unchecked.value.param_list()?;
    if left.self_param().map(|param| param.mut_token().is_some())
        != right.self_param().map(|param| param.mut_token().is_some())
    {
        return Some(false);
    }
    let left = left.params().map(binding).collect::<Option<Vec<_>>>()?;
    let right = right.params().map(binding).collect::<Option<Vec<_>>>()?;
    Some(left == right)
}

fn matching(sema: &Sema<'_>, checked: Function, unchecked: Function) -> bool {
    let db = sema.db;
    let Some(checked_item) = checked.as_assoc_item(db) else {
        return false;
    };
    let Some(unchecked_item) = unchecked.as_assoc_item(db) else {
        return false;
    };
    let (AssocItemContainer::Impl(checked_impl), AssocItemContainer::Impl(unchecked_impl)) =
        (checked_item.container(db), unchecked_item.container(db))
    else {
        return false;
    };
    if checked_impl != unchecked_impl
        || checked_impl.trait_(db).is_some()
        || !GenericDef::Impl(checked_impl).params(db).is_empty()
        || checked.is_unsafe(db)
        || !unchecked.is_unsafe(db)
        || checked.is_varargs(db) != unchecked.is_varargs(db)
        || !GenericDef::Function(checked).params(db).is_empty()
        || !GenericDef::Function(unchecked).params(db).is_empty()
        || checked_item.visibility(db) != unchecked_item.visibility(db)
        || written_signatures(sema, checked, unchecked) != Some(true)
    {
        return false;
    }
    let checked_params = checked.assoc_fn_params(db);
    let unchecked_params = unchecked.assoc_fn_params(db);
    if checked_params.len() != unchecked_params.len()
        || !checked_params
            .iter()
            .zip(&unchecked_params)
            .all(|(left, right)| !left.ty().contains_unknown() && left.ty() == right.ty())
    {
        return false;
    }
    let checked_return = checked.ret_type(db);
    let Some(container) = typed_container(sema, &checked_return) else {
        return false;
    };
    let Some(unwrapped) = checked_return.type_arguments().next() else {
        return false;
    };
    let unchecked_return = unchecked.ret_type(db);
    matches!(
        container,
        crate::extraction::Container::Option | crate::extraction::Container::Result
    ) && unchecked_return == unwrapped
}

pub fn of(sema: &Sema<'_>, source: &SourceFile, span: Span) -> Result<Answer, Reason> {
    let expression = node::<ast::Expr>(source, span).ok_or(Reason::NoNode)?;
    let scope = sema.scope(expression.syntax()).ok_or(Reason::Unresolved)?;
    let owner = expression
        .syntax()
        .ancestors()
        .find_map(ast::Fn::cast)
        .and_then(|function| sema.to_def(&function));
    let checked = function(sema, expression).ok_or(Reason::Unresolved)?;
    if checked.module(sema.db).krate(sema.db) != scope.krate() {
        return Ok(Answer::Holds(false));
    }
    let Some(checked_item) = checked.as_assoc_item(sema.db) else {
        return Ok(Answer::Holds(false));
    };
    let AssocItemContainer::Impl(implementation) = checked_item.container(sema.db) else {
        return Ok(Answer::Holds(false));
    };
    if implementation.trait_(sema.db).is_some() {
        return Ok(Answer::Holds(false));
    }
    let sibling_name = format!("{}_unchecked", checked.name(sema.db).as_str());
    let sibling = implementation
        .items(sema.db)
        .into_iter()
        .find_map(|item| match item {
            AssocItem::Function(function) if function.name(sema.db).as_str() == sibling_name => {
                Some(function)
            },
            AssocItem::Function(_) | AssocItem::Const(_) | AssocItem::TypeAlias(_) => None,
        });
    Ok(Answer::Holds(sibling.is_some_and(|unchecked| {
        Some(unchecked) != owner && matching(sema, checked, unchecked)
    })))
}
