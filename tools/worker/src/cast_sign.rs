//! Sign evidence for direct operands of casts into unsigned primitives.
use ra_ap_hir::{AsAssocItem, AssocItem, AssocItemContainer, ModuleDef, PathResolution, Semantics};
use ra_ap_ide_db::RootDatabase;
use ra_ap_syntax::{
    AstNode, SourceFile, ast,
    ast::{ArithOp, BinaryOp, HasArgList},
    ast::{Expr, LiteralKind, UnaryOp},
};
use whippy_evidence::{Answer, CastModel, Constant, Reason, Span};

type Sema<'db> = Semantics<'db, RootDatabase>;

#[derive(Clone, Copy)]
enum Sign {
    Nonnegative,
    ClippyOnlyRisk,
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

fn core_operator(sema: &Sema<'_>, function: ra_ap_hir::Function) -> bool {
    let Some(item) = function.as_assoc_item(sema.db) else {
        return false;
    };
    let db = sema.db;
    let owner = match item.container(db) {
        AssocItemContainer::Trait(owner) => owner.module(db).krate(db),
        AssocItemContainer::Impl(owner) => {
            if !owner.self_ty(db).as_builtin().is_some_and(|ty| ty.is_int()) {
                return false;
            }
            owner.module(db).krate(db)
        },
    };
    owner.is_builtin(db)
        && owner
            .display_name(db)
            .is_some_and(|name| name.canonical_name().as_str() == "core")
}

fn known_sign(sema: &Sema<'_>, expr: &Expr) -> Result<Option<Sign>, Reason> {
    Ok(match crate::constant::direct(sema, expr)? {
        Constant::Integer(value) => Some(if value < 0 {
            Sign::MayBeNegative
        } else {
            Sign::Nonnegative
        }),
        Constant::Runtime | Constant::Unknown => None,
    })
}

fn primitive_arithmetic(sema: &Sema<'_>, binary: &ast::BinExpr, depth: u8) -> Result<Sign, Reason> {
    if !sema
        .type_of_expr(&Expr::BinExpr(binary.clone()))
        .ok_or(Reason::UnknownType)?
        .original
        .as_builtin()
        .is_some_and(|ty| ty.is_int())
    {
        return Ok(Sign::Unsupported);
    }
    let function = sema.resolve_bin_expr(binary).ok_or(Reason::Unresolved)?;
    if !core_operator(sema, function) {
        return Ok(Sign::Unsupported);
    }
    if let Some(sign) = known_sign(sema, &Expr::BinExpr(binary.clone()))? {
        return Ok(sign);
    }
    let BinaryOp::ArithOp(operator) = binary.op_kind().ok_or(Reason::NoNode)? else {
        return Ok(Sign::Unsupported);
    };
    match operator {
        ArithOp::Rem | ArithOp::Shr => {
            let left = binary.lhs().ok_or(Reason::NoNode)?;
            signed(sema, left, depth)
        },
        ArithOp::Add | ArithOp::Sub | ArithOp::Mul | ArithOp::Div | ArithOp::Shl => {
            Ok(Sign::MayBeNegative)
        },
        ArithOp::BitXor | ArithOp::BitOr | ArithOp::BitAnd => Ok(Sign::Unsupported),
    }
}

fn core_power(sema: &Sema<'_>, method: &ast::MethodCallExpr) -> Result<Option<Sign>, Reason> {
    if method.name_ref().is_none_or(|name| {
        !matches!(
            name.text(),
            "pow" | "saturating_pow" | "wrapping_pow" | "checked_pow"
        )
    }) {
        return Ok(None);
    }
    let function = sema.resolve_method_call(method).ok_or(Reason::Unresolved)?;
    if !core_signed_item(
        sema,
        function.as_assoc_item(sema.db).ok_or(Reason::Unresolved)?,
    ) {
        return Ok(None);
    }
    let exponent = method
        .arg_list()
        .ok_or(Reason::NoNode)?
        .args()
        .next()
        .ok_or(Reason::NoNode)?;
    let Constant::Integer(exponent) = crate::constant::direct(sema, &exponent)? else {
        return Ok(Some(Sign::MayBeNegative));
    };
    // A signed square can wrap below zero. The only safe exponent here is zero.
    if method
        .name_ref()
        .is_some_and(|name| name.text() == "wrapping_pow")
    {
        return Ok(Some(if exponent == 0 {
            Sign::ClippyOnlyRisk
        } else {
            Sign::MayBeNegative
        }));
    }
    if exponent % 2 == 0 {
        return Ok(Some(Sign::Nonnegative));
    }
    Ok(Some(Sign::MayBeNegative))
}

fn extracted_sign(
    sema: &Sema<'_>,
    method: &ast::MethodCallExpr,
    depth: u8,
) -> Result<Option<Sign>, Reason> {
    use whippy_evidence::{Definition, Origin, Owner};

    if method.name_ref().is_none_or(|name| {
        !matches!(
            name.text(),
            "unwrap" | "expect" | "unwrap_unchecked" | "unwrap_err_unchecked"
        )
    }) {
        return Ok(None);
    }
    let Some(remaining) = depth.checked_sub(1) else {
        return Ok(Some(Sign::Unsupported));
    };
    let definition = crate::definition::method(sema, method).ok_or(Reason::Unresolved)?;
    if !matches!(definition, Definition::Method {
        owner: Owner::Inherent { origin: Origin::Builtin, path }, ..
    } if matches!(path.as_str(), "option::Option" | "result::Result"))
    {
        return Ok(Some(Sign::Unsupported));
    }
    let receiver = ungroup(method.receiver().ok_or(Reason::NoNode)?)?;
    if let Expr::MethodCallExpr(inner) = receiver {
        if inner
            .name_ref()
            .is_some_and(|name| name.text() == "checked_pow")
        {
            let Some(power) = core_power(sema, &inner)? else {
                return Ok(None);
            };
            let name = method.name_ref().ok_or(Reason::NoNode)?;
            let sign = match name.text() {
                // The pinned pass retains sign uncertainty on zero-argument unwrap.
                "unwrap" if matches!(power, Sign::Nonnegative) => Sign::ClippyOnlyRisk,
                "expect" => {
                    let base = inner.receiver().ok_or(Reason::NoNode)?;
                    if matches!(known_sign(sema, &base)?, Some(Sign::Nonnegative)) {
                        Sign::Nonnegative
                    } else {
                        power
                    }
                },
                _ => power,
            };
            return Ok(Some(sign));
        }
        return extracted_sign(sema, &inner, remaining);
    }
    if let Expr::PathExpr(path) = receiver
        && matches!(
            sema.resolve_path(&path.path().ok_or(Reason::NoNode)?),
            Some(PathResolution::Local(_))
        )
    {
        return Ok(Some(Sign::MayBeNegative));
    }
    Ok(Some(Sign::Unsupported))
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
    if let Some(method) = unsafe_method(&expr)?
        && let Some(sign) = extracted_sign(sema, &method, remaining)?
    {
        return Ok(sign);
    }
    if let Expr::BinExpr(binary) = &expr {
        return primitive_arithmetic(sema, binary, remaining);
    }
    if let Expr::MethodCallExpr(method) = &expr
        && let Some(sign) = extracted_sign(sema, method, remaining)?
    {
        return Ok(sign);
    }
    if let Expr::MethodCallExpr(method) = &expr
        && let Some(sign) = core_power(sema, method)?
    {
        return Ok(sign);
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

fn unsafe_method(expr: &Expr) -> Result<Option<ast::MethodCallExpr>, Reason> {
    if let Expr::BlockExpr(block) = expr
        && block.unsafe_token().is_some()
        && block.label().is_none()
        && block
            .stmt_list()
            .is_some_and(|list| list.statements().next().is_none())
        && let Some(tail) = block.tail_expr()
        && let Expr::MethodCallExpr(method) = ungroup(tail)?
    {
        return Ok(Some(method));
    }
    Ok(None)
}

fn unchecked_magnitude(sema: &Sema<'_>, extract: &ast::MethodCallExpr) -> Result<bool, Reason> {
    if extract
        .name_ref()
        .is_none_or(|name| name.text() != "unwrap_unchecked")
    {
        return Ok(false);
    }
    let Expr::MethodCallExpr(checked) = ungroup(extract.receiver().ok_or(Reason::NoNode)?)? else {
        return Ok(false);
    };
    if checked
        .name_ref()
        .is_none_or(|name| !matches!(name.text(), "checked_abs" | "checked_isqrt"))
    {
        return Ok(false);
    }
    let method = sema
        .resolve_method_call(&checked)
        .ok_or(Reason::Unresolved)?;
    Ok(method
        .as_assoc_item(sema.db)
        .is_some_and(|item| core_signed_item(sema, item)))
}

pub fn of(
    sema: &Sema<'_>,
    source: &SourceFile,
    span: Span,
    model: CastModel,
) -> Result<Answer, Reason> {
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
    let operand = ungroup(operand)?;
    if model == CastModel::Clippy
        && source.original.as_builtin().is_some_and(|ty| ty.is_int())
        && let Some(method) = unsafe_method(&operand)?
        && unchecked_magnitude(sema, &method)?
    {
        return Ok(Answer::Holds(true));
    }
    risk(sema, operand, source.original.as_builtin(), model).map(Answer::Holds)
}

pub(crate) fn risk(
    sema: &Sema<'_>,
    operand: Expr,
    source: Option<ra_ap_hir::BuiltinType>,
    model: CastModel,
) -> Result<bool, Reason> {
    Ok(match source {
        Some(ty) if ty.is_float() => true,
        Some(ty) if ty.is_int() => match signed(sema, operand, 16)? {
            Sign::Nonnegative | Sign::Unsupported => false,
            Sign::MayBeNegative => true,
            Sign::ClippyOnlyRisk => model == CastModel::Clippy,
        },
        Some(_) | None => false,
    })
}
