//! Standard vector operations and the direct expansion of the built-in vector macro.
use ra_ap_hir::{ModuleDef, PathResolution, Semantics, Type};
use ra_ap_ide_db::RootDatabase;
use ra_ap_syntax::{AstNode, SourceFile, ast, ast::HasArgList};
use whippy_evidence::{Answer, Constant, Definition, Origin, Owner, Reason, Span};

use crate::{answer::node, definition};

type Sema<'a> = Semantics<'a, RootDatabase>;

pub(crate) fn builtin_type(sema: &Sema<'_>, ty: &Type<'_>) -> Option<String> {
    definition::builtin_path(sema.db, ModuleDef::Adt(ty.as_adt()?))
}

pub(crate) fn builtin_macro(sema: &Sema<'_>, call: &ast::MacroCall) -> bool {
    sema.resolve_macro_call(call).is_some_and(|item| {
        item.name(sema.db).as_str() == "vec"
            && item.module(sema.db).krate(sema.db).is_builtin(sema.db)
    })
}

pub(crate) fn unparen(mut expr: ast::Expr) -> Option<ast::Expr> {
    while let ast::Expr::ParenExpr(paren) = expr {
        expr = paren.expr()?;
    }
    Some(expr)
}

fn function<'db>(sema: &Sema<'db>, call: &ast::CallExpr) -> Option<ra_ap_hir::Function> {
    let ast::Expr::PathExpr(callee) = call.expr()? else {
        return None;
    };
    let PathResolution::Def(ModuleDef::Function(function)) = sema.resolve_path(&callee.path()?)?
    else {
        return None;
    };
    Some(function)
}

fn vector_inherent(sema: &Sema<'_>, call: &ast::CallExpr, expected: &str) -> bool {
    matches!(definition::call(sema, call), Some(Definition::Method {
        owner: Owner::Inherent { origin: Origin::Builtin, path }, name
    }) if path == "vec::Vec" && name == expected)
}

pub(crate) fn empty(sema: &Sema<'_>, source: &SourceFile, span: Span) -> Result<Answer, Reason> {
    let expr = node::<ast::Expr>(source, span).ok_or(Reason::NoNode)?;
    let result = match expr {
        ast::Expr::MacroExpr(expr) => {
            let call = expr.macro_call().ok_or(Reason::NoNode)?;
            builtin_macro(sema, &call)
                && call.token_tree().is_some_and(|tree| {
                    tree.syntax()
                        .children_with_tokens()
                        .filter(|e| !e.kind().is_trivia())
                        .count()
                        == 2
                })
        },
        ast::Expr::CallExpr(call) => {
            let item = function(sema, &call).ok_or(Reason::Unresolved)?;
            let info = sema
                .type_of_expr(&ast::Expr::CallExpr(call))
                .ok_or(Reason::UnknownType)?;
            item.name(sema.db).as_str() == "default"
                && definition::builtin_trait_method(sema.db, item, "default::Default")
                && builtin_type(sema, &info.original).as_deref() == Some("vec::Vec")
        },
        _ => false,
    };
    Ok(Answer::Holds(result))
}

pub(crate) fn standard_repeat(
    sema: &Sema<'_>,
    source: &SourceFile,
    span: Span,
) -> Result<Answer, Reason> {
    let call = node::<ast::CallExpr>(source, span).ok_or(Reason::NoNode)?;
    let item = function(sema, &call).ok_or(Reason::Unresolved)?;
    let path = definition::builtin_path(sema.db, ModuleDef::Function(item));
    Ok(Answer::Holds(
        path.as_deref() == Some("iter::sources::repeat::repeat"),
    ))
}

pub(crate) fn same_drain_collection(
    sema: &Sema<'_>,
    source: &SourceFile,
    span: Span,
) -> Result<Answer, Reason> {
    let collect = node::<ast::MethodCallExpr>(source, span).ok_or(Reason::NoNode)?;
    let Some(ast::Expr::MethodCallExpr(drain)) = collect.receiver().and_then(unparen) else {
        return Ok(Answer::Holds(false));
    };
    let drain_method = definition::method(sema, &drain).ok_or(Reason::Unresolved)?;
    let Definition::Method {
        owner: Owner::Inherent {
            origin: Origin::Builtin,
            path,
        },
        name,
    } = drain_method
    else {
        return Ok(Answer::Holds(false));
    };
    if name != "drain"
        || !matches!(
            path.as_str(),
            "vec::Vec"
                | "collections::vec_deque::VecDeque"
                | "collections::binary_heap::BinaryHeap"
                | "collections::hash::map::HashMap"
                | "collections::hash::set::HashSet"
                | "string::String"
        )
    {
        return Ok(Answer::Holds(false));
    }
    let receiver = drain.receiver().ok_or(Reason::NoNode)?;
    let original = sema
        .type_of_expr(&receiver)
        .ok_or(Reason::UnknownType)?
        .original;
    let result = sema
        .type_of_expr(&ast::Expr::MethodCallExpr(collect))
        .ok_or(Reason::UnknownType)?
        .original;
    let collection = original.as_reference().map_or(original, |(inner, _)| inner);
    if collection.contains_unknown() || result.contains_unknown() {
        return Err(Reason::UnknownType);
    }
    Ok(Answer::Holds(collection == result))
}

pub(crate) enum VectorArguments {
    Empty,
    Repeat { value: ast::Expr, length: ast::Expr },
    Elements(ast::ArrayExpr),
}

pub(crate) fn arguments(
    sema: &Sema<'_>,
    call: &ast::MacroCall,
) -> Result<Option<VectorArguments>, Reason> {
    if !builtin_macro(sema, call) {
        return Ok(None);
    }
    let expanded = sema.expand_macro_call(call).ok_or(Reason::Unresolved)?;
    let root = expanded.value;
    let expr = ast::Expr::cast(root.clone())
        .or_else(|| {
            // Macros in statement position expand to a statement-list root.
            root.children().find_map(|child| {
                ast::ExprStmt::cast(child.clone())
                    .and_then(|statement| statement.expr())
                    .or_else(|| ast::Expr::cast(child))
            })
        })
        .and_then(unparen)
        .ok_or(Reason::NoNode)?;
    let ast::Expr::CallExpr(expansion) = expr else {
        return Ok(None);
    };
    let callee = expansion.expr().ok_or(Reason::NoNode)?;
    let ast::Expr::PathExpr(callee) = callee else {
        return Ok(None);
    };
    let name = callee
        .path()
        .and_then(|p| p.segment()?.name_ref())
        .ok_or(Reason::NoNode)?;
    let list = expansion.arg_list().ok_or(Reason::NoNode)?;
    let mut args = list.args();
    match (name.text(), args.next(), args.next()) {
        ("new", None, None) => Ok(Some(VectorArguments::Empty)),
        ("from_elem", Some(value), Some(length)) => {
            Ok(Some(VectorArguments::Repeat { value, length }))
        },
        ("box_assume_init_into_vec_unsafe", Some(ast::Expr::CallExpr(write_box)), None) => {
            let Some(ast::Expr::ArrayExpr(array)) =
                write_box.arg_list().and_then(|list| list.args().nth(1))
            else {
                return Ok(None);
            };
            Ok(Some(VectorArguments::Elements(array)))
        },
        _ => Ok(None),
    }
}

pub(crate) fn repeated_capacity(
    sema: &Sema<'_>,
    source: &SourceFile,
    span: Span,
) -> Result<Answer, Reason> {
    let call = node::<ast::MacroCall>(source, span).ok_or(Reason::NoNode)?;
    let Some(VectorArguments::Repeat { value, length }) = arguments(sema, &call)? else {
        return Ok(Answer::Holds(false));
    };
    let Some(ast::Expr::CallExpr(value)) = unparen(value) else {
        return Ok(Answer::Holds(false));
    };
    if !vector_inherent(sema, &value, "with_capacity") {
        return Ok(Answer::Holds(false));
    }
    Ok(Answer::Holds(matches!(
        crate::constant::of(sema, &length)?,
        Constant::Integer(2..)
    )))
}

pub(crate) fn repeated_pointer(
    sema: &Sema<'_>,
    source: &SourceFile,
    span: Span,
) -> Result<Answer, Reason> {
    let call = node::<ast::MacroCall>(source, span).ok_or(Reason::NoNode)?;
    let Some(VectorArguments::Repeat { value, .. }) = arguments(sema, &call)? else {
        return Ok(Answer::Holds(false));
    };
    let Some(ast::Expr::CallExpr(constructor)) = unparen(value) else {
        return Ok(Answer::Holds(false));
    };
    let Some(Definition::Method {
        owner: Owner::Inherent {
            origin: Origin::Builtin,
            path,
        },
        name,
    }) = definition::call(sema, &constructor)
    else {
        return Ok(Answer::Holds(false));
    };
    if name == "new" && matches!(path.as_str(), "rc::Rc" | "sync::Arc") {
        return Ok(Answer::Holds(true));
    }
    let ty = sema
        .type_of_expr(&ast::Expr::CallExpr(constructor))
        .ok_or(Reason::UnknownType)?
        .original;
    Ok(Answer::Holds(matches!(
        builtin_type(sema, &ty).as_deref(),
        Some("rc::Weak" | "sync::Weak")
    )))
}
