//! Sign evidence for direct operands of casts into unsigned primitives.
use ra_ap_hir::{AsAssocItem, AssocItem, AssocItemContainer, ModuleDef, PathResolution, Semantics};
use ra_ap_ide_db::RootDatabase;
use ra_ap_syntax::{
    AstNode, SourceFile, ast,
    ast::{Expr, LiteralKind, UnaryOp},
};
use whippy_evidence::{Answer, Reason, Span};

type Sema<'db> = Semantics<'db, RootDatabase>;

#[derive(Clone, Copy)]
enum Sign {
    Nonnegative,
    MayBeNegative,
    Unsupported,
}

fn ungroup(mut expr: Expr) -> Result<Expr, Reason> {
    while let Expr::ParenExpr(paren) = expr {
        expr = paren.expr().ok_or(Reason::NoNode)?;
    }
    Ok(expr)
}

fn core_signed_item(sema: &Sema<'_>, item: AssocItem) -> bool {
    let db = sema.db;
    if let AssocItemContainer::Impl(owner) = item.container(db) {
        let krate = owner.module(db).krate(db);
        return krate.is_builtin(db)
            && krate
                .display_name(db)
                .is_some_and(|name| name.canonical_name().as_str() == "core")
            && owner.trait_(db).is_none()
            && owner.self_ty(db).as_builtin().is_some_and(|ty| ty.is_int());
    }
    false
}

fn literal_sign(literal: &ast::Literal, negated: bool) -> Result<Sign, Reason> {
    let LiteralKind::IntNumber(number) = literal.kind() else {
        return Ok(Sign::Unsupported);
    };
    let magnitude = number
        .value()
        .map_err(|_invalid_integer| Reason::InvalidLiteral)?;
    Ok(if negated && magnitude != 0 {
        Sign::MayBeNegative
    } else {
        Sign::Nonnegative
    })
}

fn signed(sema: &Sema<'_>, expr: Expr, depth: u8) -> Result<Sign, Reason> {
    let Some(remaining) = depth.checked_sub(1) else {
        return Ok(Sign::Unsupported);
    };
    let expr = ungroup(expr)?;
    if let Expr::Literal(literal) = &expr {
        return literal_sign(literal, false);
    }
    if let Expr::PrefixExpr(prefix) = &expr
        && prefix.op_kind() == Some(UnaryOp::Neg)
        && let Expr::Literal(literal) = ungroup(prefix.expr().ok_or(Reason::NoNode)?)?
    {
        return literal_sign(&literal, true);
    }
    if let Expr::PathExpr(path) = &expr {
        let path = path.path().ok_or(Reason::NoNode)?;
        return match sema.resolve_path(&path).ok_or(Reason::Unresolved)? {
            PathResolution::Local(_) => Ok(Sign::MayBeNegative),
            PathResolution::Def(ModuleDef::Const(item)) => {
                if item
                    .as_assoc_item(sema.db)
                    .is_some_and(|item| core_signed_item(sema, item))
                {
                    match item.name(sema.db).as_ref().map(ra_ap_hir::Name::as_str) {
                        Some("MAX") => return Ok(Sign::Nonnegative),
                        Some("MIN") => return Ok(Sign::MayBeNegative),
                        Some(_) | None => {},
                    }
                }
                let Some(source) = sema.source(item) else {
                    return Ok(Sign::Unsupported);
                };
                let body = source.value.body().ok_or(Reason::NoNode)?;
                signed(sema, body, remaining)
            },
            PathResolution::Def(_)
            | PathResolution::TypeParam(_)
            | PathResolution::ConstParam(_)
            | PathResolution::SelfType(_)
            | PathResolution::BuiltinAttr(_)
            | PathResolution::ToolModule(_)
            | PathResolution::DeriveHelper(_) => Ok(Sign::Unsupported),
        };
    }
    if let Expr::MethodCallExpr(method) = &expr
        && let Some(name) = method.name_ref()
        && matches!(name.text(), "abs" | "saturating_abs")
    {
        let function = sema.resolve_method_call(method).ok_or(Reason::Unresolved)?;
        if function
            .as_assoc_item(sema.db)
            .is_some_and(|item| core_signed_item(sema, item))
        {
            return Ok(if name.text() == "abs" {
                Sign::MayBeNegative
            } else {
                Sign::Nonnegative
            });
        }
    }
    Ok(Sign::Unsupported)
}

pub fn of(sema: &Sema<'_>, source: &SourceFile, span: Span) -> Result<Answer, Reason> {
    let cast = crate::answer::node::<ast::CastExpr>(source, span).ok_or(Reason::NoNode)?;
    if cast
        .syntax()
        .descendants()
        .any(|node| ast::MacroCall::can_cast(node.kind()))
    {
        return Ok(Answer::Holds(false));
    }
    let operand = cast.expr().ok_or(Reason::NoNode)?;
    let target = sema.type_of_expr(&cast.into()).ok_or(Reason::UnknownType)?;
    if !target.original.as_builtin().is_some_and(|ty| ty.is_uint()) {
        return Ok(Answer::Holds(false));
    }
    let source = sema.type_of_expr(&operand).ok_or(Reason::UnknownType)?;
    let risk = match source.original.as_builtin() {
        Some(ty) if ty.is_float() => true,
        Some(ty) if ty.is_int() => matches!(signed(sema, operand, 16)?, Sign::MayBeNegative),
        Some(_) | None => false,
    };
    Ok(Answer::Holds(risk))
}
