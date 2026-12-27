//! Function item and adjustment evidence for directly forwarding closures.
use ra_ap_hir::{
    Adt, Function, GenericDef, HirFileId, ModuleDef, PathResolution, Semantics, StructKind, Type,
};
use ra_ap_ide_db::RootDatabase;
use ra_ap_syntax::{
    AstNode, SourceFile, ast,
    ast::{HasArgList, HasAttrs},
};
use whippy_evidence::{Answer, Reason, Span};

type Sema<'db> = Semantics<'db, RootDatabase>;

pub(crate) fn ungroup(mut expression: ast::Expr) -> Result<ast::Expr, Reason> {
    while let ast::Expr::ParenExpr(group) = expression {
        expression = group.expr().ok_or(Reason::NoNode)?;
    }
    Ok(expression)
}

pub(crate) fn safe_function(
    sema: &Sema<'_>,
    function: Function,
) -> Result<Option<ast::Fn>, Reason> {
    let db = sema.db;
    if function.is_unsafe(db) || function.is_async(db) || function.is_varargs(db) {
        return Ok(None);
    }
    let source = sema.source(function).ok_or(Reason::NoNode)?;
    Ok((matches!(source.file_id, HirFileId::FileId(_))
        && source.value.abi().is_none()
        && !source.value.attrs().any(|attr| {
            attr.syntax().descendants_with_tokens().any(|element| {
                element
                    .as_token()
                    .is_some_and(|token| matches!(token.text(), "track_caller" | "target_feature"))
            })
        }))
    .then_some(source.value))
}

fn written_callable(sema: &Sema<'_>, path: &ast::Path) -> Result<bool, Reason> {
    let db = sema.db;
    let definition = sema.resolve_path(path).ok_or(Reason::Unresolved)?;
    if let PathResolution::Def(ModuleDef::Function(function)) = definition {
        return safe_function(sema, function).map(|source| source.is_some());
    }
    if let PathResolution::Def(ModuleDef::Adt(Adt::Struct(item))) = definition {
        let source = sema.source(item).ok_or(Reason::NoNode)?;
        return Ok(
            item.kind(db) == StructKind::Tuple && matches!(source.file_id, HirFileId::FileId(_))
        );
    }
    if let PathResolution::Def(ModuleDef::EnumVariant(item)) = definition {
        let source = sema.source(item).ok_or(Reason::NoNode)?;
        return Ok(
            item.kind(db) == StructKind::Tuple && matches!(source.file_id, HirFileId::FileId(_))
        );
    }
    Ok(false)
}

fn stable_type<'db>(sema: &Sema<'db>, ty: &Type<'db>) -> bool {
    if ty.contains_unknown() || !ty.generic_params(sema.db).is_empty() {
        return false;
    }
    // The public callable signature erases regions. Avoid concluding that
    // matching erased types also match higher-ranked or early-bound lifetimes.
    let mut stable = true;
    ty.walk(sema.db, |part| {
        stable &= !part.is_reference()
            && part
                .as_adt()
                .is_none_or(|adt| GenericDef::Adt(adt).lifetime_params(sema.db).is_empty());
    });
    stable
}

fn unchanged(sema: &Sema<'_>, expression: &ast::Expr) -> Result<bool, Reason> {
    let info = sema.type_of_expr(expression).ok_or(Reason::UnknownType)?;
    Ok(stable_type(sema, &info.original)
        && info
            .adjusted
            .as_ref()
            .is_none_or(|adjusted| *adjusted == info.original))
}

pub fn of(sema: &Sema<'_>, source: &SourceFile, span: Span) -> Result<Answer, Reason> {
    let closure = crate::answer::node::<ast::ClosureExpr>(source, span).ok_or(Reason::NoNode)?;
    let body = ungroup(closure.body().ok_or(Reason::NoNode)?)?;
    let ast::Expr::CallExpr(call) = &body else {
        return Err(Reason::NoNode);
    };
    let callee = ungroup(call.expr().ok_or(Reason::NoNode)?)?;
    let ast::Expr::PathExpr(path) = &callee else {
        return Err(Reason::NoNode);
    };
    if !written_callable(sema, &path.path().ok_or(Reason::NoNode)?)? || !unchanged(sema, &callee)? {
        return Ok(Answer::Holds(false));
    }

    let output = sema.type_of_expr(&body).ok_or(Reason::UnknownType)?;
    if output.has_adjustment() || output.original.is_never() || !stable_type(sema, &output.original)
    {
        return Ok(Answer::Holds(false));
    }
    for argument in call.arg_list().ok_or(Reason::NoNode)?.args() {
        if !unchanged(sema, &ungroup(argument)?)? {
            return Ok(Answer::Holds(false));
        }
    }
    let info = sema
        .type_of_expr(&closure.into())
        .ok_or(Reason::UnknownType)?;
    let closure = info.original.as_closure().ok_or(Reason::UnknownType)?;
    Ok(Answer::Holds(closure.captured_items(sema.db).is_empty()))
}
