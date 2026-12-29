//! Answers about what a name resolves to and what its value may be done with.
use ra_ap_hir::{ModuleDef, PathResolution, Semantics};
use ra_ap_ide_db::RootDatabase;
use ra_ap_syntax::{
    SourceFile, ast,
    ast::{HasArgList, HasAttrs},
};
use whippy_evidence::{Answer, Reason, Span};
use crate::{answer::node, listed::Listed};

pub fn listed(
    sema: &Semantics<'_, RootDatabase>,
    source: &SourceFile,
    span: Span,
    listed: &Listed,
) -> Result<Answer, Reason> {
    let definition = if let Some(call) = node::<ast::MethodCallExpr>(source, span) {
        sema.resolve_method_call(&call).map(ModuleDef::Function)
    } else {
        let path = node::<ast::Path>(source, span).ok_or(Reason::NoNode)?;
        match sema.resolve_path(&path) {
            Some(PathResolution::Def(definition)) => Some(definition),
            Some(
                PathResolution::Local(_)
                | PathResolution::TypeParam(_)
                | PathResolution::ConstParam(_)
                | PathResolution::SelfType(_)
                | PathResolution::BuiltinAttr(_)
                | PathResolution::ToolModule(_)
                | PathResolution::DeriveHelper(_),
            )
            | None => None,
        }
    };
    let definition = definition.ok_or(Reason::Unresolved)?;
    Ok(Answer::Listed(
        listed.path_of(sema.db, definition).map(str::to_owned),
    ))
}

pub fn marked(node: &impl HasAttrs) -> bool {
    node.attrs().any(|attribute| {
        attribute.meta().is_some_and(|meta| {
            let text = ra_ap_syntax::AstNode::syntax(&meta).text().to_string();
            text == "must_use" || text.starts_with("must_use ") || text.starts_with("must_use=")
        })
    })
}

fn marked_function(sema: &Semantics<'_, RootDatabase>, function: ra_ap_hir::Function) -> bool {
    let own = |function| {
        sema.source(function)
            .is_some_and(|found| marked(&found.value))
    };
    // An implementation inherits what the trait declares.
    own(function)
        || matches!(
            crate::listed::declared(sema.db, ModuleDef::Function(function)),
            Some(ModuleDef::Function(declaration)) if own(declaration)
        )
}

fn marked_type(sema: &Semantics<'_, RootDatabase>, ty: &ra_ap_hir::Type<'_>) -> bool {
    if ty.as_coroutine().is_some() {
        return true;
    }
    let Some(adt) = ty.as_adt() else {
        return false;
    };
    // A result that cannot fail is judged by what it carries.
    let mut arguments = ty.type_arguments();
    if adt.name(sema.db).as_str() == "Result"
        && let (Some(value), Some(error)) = (arguments.next(), arguments.next())
        && (error.is_never()
            || matches!(error.as_adt(), Some(ra_ap_hir::Adt::Enum(item)) if item.variants(sema.db).is_empty()))
    {
        return marked_type(sema, &value);
    }
    sema.source(adt).is_some_and(|found| marked(&found.value))
}

pub fn must_use(
    sema: &Semantics<'_, RootDatabase>,
    source: &SourceFile,
    span: Span,
) -> Result<Answer, Reason> {
    if must_use_function(sema, source, span)? {
        return Ok(Answer::Holds(true));
    }
    must_use_type(sema, source, span).map(Answer::Holds)
}

pub fn must_use_function(
    sema: &Semantics<'_, RootDatabase>,
    source: &SourceFile,
    span: Span,
) -> Result<bool, Reason> {
    let called = if let Some(call) = node::<ast::MethodCallExpr>(source, span) {
        sema.resolve_method_call(&call)
    } else if let Some(ast::Expr::PathExpr(callee)) =
        node::<ast::CallExpr>(source, span).and_then(|call| ast::CallExpr::expr(&call))
    {
        match callee.path().and_then(|path| sema.resolve_path(&path)) {
            Some(PathResolution::Def(ModuleDef::Function(function))) => Some(function),
            _ => None,
        }
    } else {
        None
    };
    Ok(called.is_some_and(|function| marked_function(sema, function)))
}

pub fn must_use_type(
    sema: &Semantics<'_, RootDatabase>,
    source: &SourceFile,
    span: Span,
) -> Result<bool, Reason> {
    let expr = node::<ast::Expr>(source, span).ok_or(Reason::NoNode)?;
    let info = sema.type_of_expr(&expr).ok_or(Reason::UnknownType)?;
    if info.original.is_unknown() {
        return Err(Reason::UnknownType);
    }
    Ok(marked_type(sema, &info.adjusted()))
}

pub fn lifetime_free_trait(
    sema: &Semantics<'_, RootDatabase>,
    source: &SourceFile,
    span: Span,
) -> Result<Answer, Reason> {
    let path = node::<ast::Path>(source, span).ok_or(Reason::NoNode)?;
    let PathResolution::Def(ModuleDef::Trait(item)) =
        sema.resolve_path(&path).ok_or(Reason::Unresolved)?
    else {
        return Ok(Answer::Holds(false));
    };
    Ok(Answer::Holds(
        ra_ap_hir::GenericDef::Trait(item)
            .lifetime_params(sema.db)
            .is_empty(),
    ))
}

fn called_function(
    sema: &Semantics<'_, RootDatabase>,
    call: &ast::CallExpr,
) -> Option<ra_ap_hir::Function> {
    let ast::Expr::PathExpr(callee) = call.expr()? else {
        return None;
    };
    let PathResolution::Def(ModuleDef::Function(function)) = sema.resolve_path(&callee.path()?)?
    else {
        return None;
    };
    Some(function)
}

pub fn panic_any(
    sema: &Semantics<'_, RootDatabase>,
    source: &SourceFile,
    span: Span,
) -> Result<Answer, Reason> {
    let call = node::<ast::CallExpr>(source, span).ok_or(Reason::NoNode)?;
    let db = sema.db;
    Ok(Answer::Holds(called_function(sema, &call).is_some_and(
        |function| {
            let krate = function.module(db).krate(db);
            krate.is_builtin(db)
                && krate
                    .display_name(db)
                    .is_some_and(|name| name.canonical_name().as_str() == "std")
                && ModuleDef::Function(function)
                    .canonical_path(db, krate.edition(db))
                    .as_deref()
                    == Some("panic::panic_any")
        },
    )))
}

/// Dropping a `Copy` value ends nothing. References have a lint of their own.
pub fn drops_copy(
    sema: &Semantics<'_, RootDatabase>,
    source: &SourceFile,
    span: Span,
) -> Result<Answer, Reason> {
    let call = node::<ast::CallExpr>(source, span).ok_or(Reason::NoNode)?;
    let Some(function) = called_function(sema, &call) else {
        return Ok(Answer::Holds(false));
    };
    let db = sema.db;
    let standard =
        function.name(db).as_str() == "drop" && function.module(db).krate(db).is_builtin(db);
    let Some(value) = standard.then(|| call.arg_list()?.args().next()).flatten() else {
        return Ok(Answer::Holds(false));
    };
    let info = sema.type_of_expr(&value).ok_or(Reason::UnknownType)?;
    Ok(Answer::Holds(
        !info.original.is_reference() && info.original.is_copy(db),
    ))
}
