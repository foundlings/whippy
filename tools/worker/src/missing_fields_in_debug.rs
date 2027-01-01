//! Resolve omitted fields in written standard Debug builders.
use std::collections::HashSet;

use crate::{answer::node, definition::builtin_path, extraction::Sema};
use ra_ap_hir::{Adt, ModuleDef};
use ra_ap_syntax::{
    AstNode, SourceFile, WalkEvent, ast,
    ast::{HasName, HasArgList},
};
use whippy_evidence::{Answer, Reason, Span};

fn standard_receiver(
    sema: &Sema<'_>,
    expression: &ast::Expr,
    expected: &str,
) -> Result<bool, Reason> {
    let ty = sema.type_of_expr(expression).ok_or(Reason::UnknownType)?;
    if ty.original.contains_unknown() {
        return Err(Reason::UnknownType);
    }
    let path = ty
        .original
        .strip_references()
        .as_adt()
        .and_then(|adt| builtin_path(sema.db, ModuleDef::Adt(adt)));
    Ok(path.as_deref() == Some(expected)
        || (expected == "fmt::DebugStruct"
            && path.as_deref() == Some("fmt::builders::DebugStruct")))
}

fn field_label(call: &ast::MethodCallExpr) -> Result<Option<String>, Reason> {
    let Some(ast::Expr::Literal(literal)) = call.arg_list().and_then(|list| list.args().next())
    else {
        return Ok(None);
    };
    match literal.kind() {
        ast::LiteralKind::String(value) => Ok(Some(
            value
                .value()
                .map_err(|_| Reason::InvalidLiteral)?
                .into_owned(),
        )),
        _ => Ok(None),
    }
}

pub fn of(sema: &Sema<'_>, source: &SourceFile, span: Span) -> Result<Answer, Reason> {
    let implementation = node::<ast::Impl>(source, span).ok_or(Reason::NoNode)?;
    let resolved_impl = sema.to_def(&implementation).ok_or(Reason::Unresolved)?;
    let trait_ref = resolved_impl.trait_ref(sema.db).ok_or(Reason::Unresolved)?;
    if builtin_path(sema.db, ModuleDef::Trait(trait_ref.trait_())).as_deref() != Some("fmt::Debug")
    {
        return Ok(Answer::Holds(false));
    }
    let Some(Adt::Struct(record)) = resolved_impl.self_ty(sema.db).as_adt() else {
        return Ok(Answer::Holds(false));
    };
    let Some(body) = implementation
        .assoc_item_list()
        .into_iter()
        .flat_map(|items| items.assoc_items())
        .find_map(|item| match item {
            ast::AssocItem::Fn(function)
                if function.name().is_some_and(|name| name.text() == "fmt") =>
            {
                function.body()
            },
            _ => None,
        })
    else {
        return Err(Reason::NoNode);
    };

    let fields = record.fields(sema.db);
    let mut expected = HashSet::new();
    for field in &fields {
        let field_ty = field.ty(sema.db);
        let phantom = field_ty
            .as_adt()
            .and_then(|adt| builtin_path(sema.db, ModuleDef::Adt(adt)))
            .is_some_and(|path| {
                matches!(
                    path.as_str(),
                    "marker::PhantomData" | "marker::PhantomPinned"
                )
            });
        if !phantom {
            expected.insert(field.name(sema.db).as_str().to_owned());
        }
    }

    let mut accessed = HashSet::new();
    let mut has_direct_field_access = false;
    let mut has_debug_struct = false;
    let mut has_finish_non_exhaustive = false;
    let mut walk = body.syntax().preorder();
    while let Some(event) = walk.next() {
        let WalkEvent::Enter(part) = event else {
            continue;
        };
        if ast::MacroCall::can_cast(part.kind()) {
            walk.skip_subtree();
            continue;
        }
        if let Some(field) = ast::FieldExpr::cast(part.clone())
            && let Some(ast::Expr::PathExpr(path)) = field.expr()
            && path.path().is_some_and(|path| {
                path.as_single_name_ref()
                    .is_some_and(|name| name.text() == "self")
            })
            && let Some(resolved) = sema.resolve_field(&field).and_then(|field| field.left())
            && fields.contains(&resolved)
        {
            accessed.insert(resolved.name(sema.db).as_str().to_owned());
            has_direct_field_access = true;
        }
        let Some(call) = ast::MethodCallExpr::cast(part) else {
            continue;
        };
        let Some(name) = call.name_ref().map(|name| name.text().to_string()) else {
            continue;
        };
        let Some(receiver) = call.receiver() else {
            continue;
        };
        if name == "debug_struct" && standard_receiver(sema, &receiver, "fmt::Formatter")? {
            has_debug_struct = true;
        } else if name == "finish_non_exhaustive"
            && standard_receiver(sema, &receiver, "fmt::DebugStruct")?
        {
            has_finish_non_exhaustive = true;
        } else if name == "field" && standard_receiver(sema, &receiver, "fmt::DebugStruct")? {
            if let Some(label) = field_label(&call)? {
                accessed.insert(label);
            }
        }
    }
    if !has_debug_struct || has_finish_non_exhaustive || !has_direct_field_access {
        return Ok(Answer::Holds(false));
    }
    Ok(Answer::Holds(
        expected.iter().any(|field| !accessed.contains(field)),
    ))
}
