//! Resolve the constructor, the source of its default, and its expected type.
use ra_ap_hir::{LangItem, ModuleDef, PathResolution, Semantics, Trait, Type};
use ra_ap_ide_db::RootDatabase;
use ra_ap_syntax::{
    AstNode, SourceFile, ast,
    ast::{ArrayExprKind, HasArgList},
};
use whippy_evidence::{Answer, Definition, Origin, Owner, Reason, Span};

use crate::{answer::node, definition};

fn inherent(found: Option<Definition>, paths: &[&str], expected: &str) -> bool {
    matches!(found, Some(Definition::Method {
        owner: Owner::Inherent { origin: Origin::Builtin, path }, name,
    }) if paths.contains(&path.as_str()) && name == expected)
}

fn standard_type(ty: &Type<'_>, db: &RootDatabase, path: &str) -> bool {
    ty.as_adt().is_some_and(|adt| {
        definition::builtin_path(db, ModuleDef::Adt(adt)).as_deref() == Some(path)
    })
}

#[derive(Clone, Copy)]
enum Source {
    TraitDefault,
    Explicit,
    Other,
}

fn default_call(sema: &Semantics<'_, RootDatabase>, call: &ast::CallExpr) -> Option<Source> {
    let ast::Expr::PathExpr(callee) = call.expr()? else {
        return Some(Source::Other);
    };
    let path = callee.path()?;
    let PathResolution::Def(ModuleDef::Function(function)) = sema.resolve_path(&path)? else {
        return Some(Source::Other);
    };
    let db = sema.db;
    let mut arguments = call.arg_list()?.args();
    let result = match (function.name(db).as_str(), arguments.next()) {
        ("default", None) if definition::builtin_trait_method(db, function, "default::Default") => {
            let trait_path = path.qualifier().and_then(|qualifier| {
                // A qualified type fixes the value's type before the outer call.
                qualifier.segment()?.name_ref()?;
                sema.resolve_path(&qualifier)
            });
            if let Some(PathResolution::Def(ModuleDef::Trait(item))) = trait_path
                && definition::builtin_path(db, ModuleDef::Trait(item)).as_deref()
                    == Some("default::Default")
            {
                return Some(Source::TraitDefault);
            }
            true
        },
        ("new", None) => inherent(
            definition::call(sema, call),
            &["vec::Vec", "string::String"],
            "new",
        ),
        ("from", Some(ast::Expr::ArrayExpr(array))) if arguments.next().is_none() => {
            let empty = match array.kind() {
                ArrayExprKind::ElementList(mut items) => items.next().is_none(),
                ArrayExprKind::Repeat { .. } => false,
            };
            let info = sema.type_of_expr(&ast::Expr::CallExpr(call.clone()))?;
            empty
                && standard_type(&info.original, db, "vec::Vec")
                && definition::builtin_trait_method(db, function, "convert::From")
        },
        _ => false,
    };
    Some(if result {
        Source::Explicit
    } else {
        Source::Other
    })
}

fn empty_vec(sema: &Semantics<'_, RootDatabase>, invocation: &ast::MacroExpr) -> Option<Source> {
    let call = invocation.macro_call()?;
    let item = sema.resolve_macro_call(&call)?;
    let tree = call.token_tree()?;
    let empty = tree
        .syntax()
        .children_with_tokens()
        .filter(|element| !element.kind().is_trivia())
        .count()
        == 2;
    Some(
        if empty
            && item.name(sema.db).as_str() == "vec"
            && item.module(sema.db).krate(sema.db).is_builtin(sema.db)
        {
            Source::Explicit
        } else {
            Source::Other
        },
    )
}

fn known_expected_type(
    sema: &Semantics<'_, RootDatabase>,
    call: &ast::CallExpr,
    source: Source,
) -> Option<bool> {
    let db = sema.db;
    let expression = ast::Expr::CallExpr(call.clone());
    let info = sema.type_of_expr(&expression)?;
    if info.original.contains_unknown() || info.has_adjustment() {
        return Some(false);
    }
    let outer = expression
        .syntax()
        .ancestors()
        .skip(1)
        .take_while(|parent| ast::ParenExpr::can_cast(parent.kind()))
        .last()
        .unwrap_or_else(|| expression.syntax().clone());
    let parent = outer.parent()?;
    let matches_expected =
        |written: &Type<'_>| standard_type(written, db, "boxed::Box") && written == &info.original;
    if let Some(binding) = ast::LetStmt::cast(parent.clone()) {
        let Some(written) = binding.ty() else {
            return Some(matches!(source, Source::TraitDefault));
        };
        if written
            .syntax()
            .descendants()
            .any(|node| ast::InferType::can_cast(node.kind()))
        {
            return Some(false);
        }
        Some(matches_expected(&sema.resolve_type(&written)?))
    } else if let Some(args) = ast::ArgList::cast(parent) {
        let index = args.args().position(|arg| arg.syntax() == &outer)?;
        let Some(ast::Expr::CallExpr(receiver)) = args.syntax().parent().and_then(ast::Expr::cast)
        else {
            return Some(false);
        };
        let callable = sema.resolve_expr_as_callable(&receiver.expr()?)?;
        let parameters = callable.as_function()?.assoc_fn_params(db);
        Some(matches_expected(parameters.get(index)?.ty()))
    } else {
        Some(false)
    }
}

/// Reusing the allocation requires a sized value behind the destination.
pub fn sized_destination(
    sema: &Semantics<'_, RootDatabase>,
    source: &SourceFile,
    span: Span,
) -> Result<Answer, Reason> {
    let expr = node::<ast::Expr>(source, span).ok_or(Reason::NoNode)?;
    let ty = sema
        .type_of_expr(&expr)
        .ok_or(Reason::UnknownType)?
        .original;
    if ty.contains_unknown() {
        return Err(Reason::UnknownType);
    }
    if !standard_type(&ty, sema.db, "boxed::Box") {
        return Ok(Answer::Holds(false));
    }
    let payload = ty.type_arguments().next().ok_or(Reason::UnknownType)?;
    let krate = sema.scope(expr.syntax()).ok_or(Reason::Unresolved)?.krate();
    let sized = Trait::lang(sema.db, krate, LangItem::Sized).ok_or(Reason::Unresolved)?;
    Ok(Answer::Holds(payload.impls_trait(sema.db, sized, &[])))
}

pub fn of(
    sema: &Semantics<'_, RootDatabase>,
    source: &SourceFile,
    span: Span,
) -> Result<Answer, Reason> {
    let call = node::<ast::CallExpr>(source, span).ok_or(Reason::NoNode)?;
    let constructor = definition::call(sema, &call).ok_or(Reason::Unresolved)?;
    if !inherent(Some(constructor), &["boxed::Box"], "new") {
        return Ok(Answer::Holds(false));
    }
    let value = call
        .arg_list()
        .and_then(|args| args.args().next())
        .ok_or(Reason::NoNode)?;
    let default = if let ast::Expr::CallExpr(call) = &value {
        default_call(sema, call)
    } else if let ast::Expr::MacroExpr(invocation) = &value {
        empty_vec(sema, invocation)
    } else {
        Some(Source::Other)
    }
    .ok_or(Reason::Unresolved)?;
    match default {
        Source::Other => Ok(Answer::Holds(false)),
        supported @ (Source::TraitDefault | Source::Explicit) => {
            known_expected_type(sema, &call, supported)
                .map(Answer::Holds)
                .ok_or(Reason::UnknownType)
        },
    }
}
