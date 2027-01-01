//! Compare concrete declared call outputs with written local annotations.
use ra_ap_hir::{GenericDef, Semantics, ModuleDef, PathResolution, AsAssocItem, AssocItemContainer};
use ra_ap_syntax::{SourceFile, ast};
use ra_ap_ide_db::RootDatabase;
use whippy_evidence::{Answer, Reason, Span};

pub(super) fn of(
    sema: &Semantics<'_, RootDatabase>,
    source: &SourceFile,
    span: Span,
) -> Result<Answer, Reason> {
    let local = super::answer::node::<ast::LetStmt>(source, span).ok_or(Reason::NoNode)?;
    let annotation = local.ty().ok_or(Reason::NoNode)?;
    let initializer = local.initializer().ok_or(Reason::NoNode)?;
    let written = sema.resolve_type(&annotation).ok_or(Reason::UnknownType)?;
    let function = match &initializer {
        ast::Expr::MethodCallExpr(call) => {
            sema.resolve_method_call(call).ok_or(Reason::Unresolved)?
        },
        ast::Expr::CallExpr(call) => {
            let callee = call.expr().ok_or(Reason::NoNode)?;
            let callable = sema
                .resolve_expr_as_callable(&callee)
                .ok_or(Reason::Unresolved)?;
            let Some(function) = callable.as_function() else {
                return Ok(Answer::Holds(false));
            };
            function
        },
        ast::Expr::PathExpr(path) => {
            let ast::Type::PathType(ty) = &annotation else {
                return Ok(Answer::Holds(false));
            };
            let Some(base) = path.path().and_then(|p| p.qualifier()) else {
                return Ok(Answer::Holds(false));
            };
            let Some(PathResolution::Def(ModuleDef::BuiltinType(primitive))) =
                sema.resolve_path(&ty.path().ok_or(Reason::NoNode)?)
            else {
                return Ok(Answer::Holds(false));
            };
            return Ok(Answer::Holds(matches!(sema.resolve_path(&base),
                Some(PathResolution::Def(ModuleDef::BuiltinType(found))) if found == primitive)));
        },
        ast::Expr::Literal(literal) => {
            let redundant = match literal.kind() {
                ast::LiteralKind::String(_)
                | ast::LiteralKind::Byte(_)
                | ast::LiteralKind::Char(_)
                | ast::LiteralKind::Bool(_)
                | ast::LiteralKind::CString(_) => true,
                ast::LiteralKind::IntNumber(number) => number.suffix().is_some(),
                ast::LiteralKind::FloatNumber(number) => number.suffix().is_some(),
                ast::LiteralKind::ByteString(_) => {
                    matches!(annotation, ast::Type::RefType(reference) if matches!(reference.ty(), Some(ast::Type::ArrayType(_))))
                },
            };
            return Ok(Answer::Holds(redundant));
        },
        _ => return Ok(Answer::Holds(false)),
    };
    let target = match &annotation {
        ast::Type::RefType(reference) if matches!(initializer, ast::Expr::MethodCallExpr(_)) => {
            reference.ty().ok_or(Reason::NoNode)?
        },
        other => other.clone(),
    };
    let ast::Type::PathType(path) = target else {
        return Ok(Answer::Holds(false));
    };
    let resolution = sema
        .resolve_path(&path.path().ok_or(Reason::NoNode)?)
        .ok_or(Reason::Unresolved)?;
    if !matches!(
        resolution,
        PathResolution::Def(ModuleDef::BuiltinType(_) | ModuleDef::Adt(_))
    ) {
        return Ok(Answer::Holds(false));
    }
    if !GenericDef::Function(function)
        .type_or_const_params(sema.db)
        .is_empty()
        || function
            .as_assoc_item(sema.db)
            .is_some_and(|item| match item.container(sema.db) {
                AssocItemContainer::Trait(_) => true,
                AssocItemContainer::Impl(owner) => owner.trait_(sema.db).is_some(),
            })
    {
        return Ok(Answer::Holds(false));
    }
    let output = function.ret_type(sema.db);
    if output.contains_unknown() || written.contains_unknown() {
        return Err(Reason::UnknownType);
    }
    Ok(Answer::Holds(written == output))
}
