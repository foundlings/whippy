//! Prove a borrowing operation takes a subobject of a const temporary.
use ra_ap_hir::{
    Adt, Adjust, AsAssocItem, AssocItem, AssocItemContainer, AutoBorrow, Const,
    GenericSubstitution, Impl, ModuleDef, PathResolution, Trait, Type,
};
use ra_ap_syntax::{AstNode, SourceFile, TextRange, ast, ast::HasArgList};
use whippy_evidence::{Answer, Constant, Reason, Span};
use crate::{
    answer::node,
    const_borrow_value::{Projection, definitely_mutable, product_value},
    definition::builtin_path,
    extraction::Sema,
};

fn ty<'db>(sema: &Sema<'db>, value: &ast::Expr) -> Result<Type<'db>, Reason> {
    Ok(sema
        .type_of_expr(value)
        .ok_or(Reason::UnknownType)?
        .original)
}

fn reference_context(expression: &ast::Expr) -> bool {
    for parent in expression.syntax().ancestors().skip(1) {
        if let Some(function) = ast::Fn::cast(parent.clone()) {
            return function.const_token().is_none();
        }
        if ast::Const::can_cast(parent.kind())
            || ast::Static::can_cast(parent.kind())
            || ast::BlockExpr::cast(parent).is_some_and(|block| block.const_token().is_some())
        {
            return false;
        }
    }
    true
}

enum Place {
    Constant(Const, Vec<Projection>),
    TraitConstant(Const),
}

fn constant_place(sema: &Sema<'_>, mut place: ast::Expr) -> Result<Option<Place>, Reason> {
    let mut projections = Vec::new();
    #[expect(
        clippy::wildcard_enum_match_arm,
        reason = "Unknown projections do not prove a constant place"
    )]
    loop {
        place = match place {
            ast::Expr::PathExpr(path) => {
                let path = path.path().ok_or(Reason::NoNode)?;
                let Some((PathResolution::Def(ModuleDef::Const(item)), substitution)) =
                    sema.resolve_path_with_subst(&path)
                else {
                    return Ok(None);
                };
                let origin = resolve_const(sema, item, substitution.as_ref(), projections)?;
                return Ok(Some(origin));
            },
            ast::Expr::ParenExpr(paren) => paren.expr().ok_or(Reason::NoNode)?,
            ast::Expr::FieldExpr(field) => {
                let field_index = field.name_ref().and_then(|name| name.as_tuple_field());
                projections.push(field_index.map_or(Projection::Unsupported, Projection::Field));
                field.expr().ok_or(Reason::NoNode)?
            },
            ast::Expr::IndexExpr(index) => {
                let base = index.base().ok_or(Reason::NoNode)?;
                let Some((_, length)) = ty(sema, &base)?.as_array(sema.db) else {
                    return Ok(None);
                };
                let index = index.index().ok_or(Reason::NoNode)?;
                let projection = match crate::constant::direct(sema, &index)? {
                    Constant::Integer(value) => usize::try_from(value)
                        .ok()
                        .filter(|&value| value < length)
                        .map(Projection::Index),
                    Constant::Runtime if length != 0 => Some(Projection::AnyIndex),
                    Constant::Runtime | Constant::Unknown => None,
                };
                let Some(projection) = projection else {
                    return Ok(None);
                };
                projections.push(projection);
                base
            },
            ast::Expr::PrefixExpr(prefix)
                if prefix.op_kind() == Some(ast::UnaryOp::Deref)
                    && sema.resolve_prefix_expr(&prefix).is_some() =>
            {
                projections.push(Projection::Unsupported);
                prefix.expr().ok_or(Reason::NoNode)?
            },
            _ => return Ok(None),
        };
        let base = ty(sema, &place)?;
        if base.is_reference() || base.is_raw_ptr() {
            return Ok(None);
        }
    }
}

fn resolve_const(
    sema: &Sema<'_>,
    item: Const,
    substitution: Option<&GenericSubstitution<'_>>,
    projections: Vec<Projection>,
) -> Result<Place, Reason> {
    if let Some(association) = item.as_assoc_item(sema.db) {
        match association.container(sema.db) {
            AssocItemContainer::Trait(trait_) => {
                let name = item.name(sema.db).ok_or(Reason::UnknownConstValue)?;
                let substitution = substitution.ok_or(Reason::UnknownConstValue)?;
                if projections.is_empty() && default_selected(sema, trait_, &name, substitution) {
                    return Ok(Place::TraitConstant(item));
                }
                return Err(Reason::UnknownConstValue);
            },
            AssocItemContainer::Impl(owner) if owner.trait_(sema.db).is_some() => {
                return if projections.is_empty() {
                    Ok(Place::TraitConstant(item))
                } else {
                    Err(Reason::UnknownConstValue)
                };
            },
            AssocItemContainer::Impl(_) => {},
        }
    }
    Ok(Place::Constant(item, projections))
}

/// An unresolved override can leave the declaration as the navigation target.
/// Require proof of a matching implementation before using a trait default.
fn default_selected(
    sema: &Sema<'_>,
    trait_: Trait,
    name: &ra_ap_hir::Name,
    substitution: &GenericSubstitution<'_>,
) -> bool {
    let types = substitution.all_types(sema.db);
    let Some((receiver, arguments)) = types.split_first() else {
        return false;
    };
    if receiver.contains_unknown()
        || receiver.as_builtin().is_none() && receiver.as_adt().is_none()
        || !receiver.impls_trait(sema.db, trait_, arguments)
    {
        return false;
    }
    let mut matching = Impl::all_for_trait(sema.db, trait_)
        .into_iter()
        .filter(|implementation| implementation.self_ty(sema.db) == *receiver);
    let Some(implementation) = matching.next() else {
        return false;
    };
    matching.next().is_none()
        && !implementation.items(sema.db).into_iter().any(|member| {
            matches!(member, AssocItem::Const(value) if value.name(sema.db).as_ref() == Some(name))
        })
}

/// Read only the active standard Option constructor and the instantiated payload type.
fn mutable_optional_payload(sema: &Sema<'_>, item: Const, ty: &Type<'_>) -> bool {
    let Some(adt @ Adt::Enum(_)) = ty.as_adt() else {
        return false;
    };
    if builtin_path(sema.db, ModuleDef::Adt(adt)).as_deref() != Some("option::Option") {
        return false;
    }
    let Some(payload) = ty.type_arguments().next() else {
        return false;
    };
    let Some(ast::Expr::CallExpr(call)) = sema.source(item).and_then(|source| source.value.body())
    else {
        return false;
    };
    let Some(ast::Expr::PathExpr(callee)) = call.expr() else {
        return false;
    };
    let Some(path) = callee.path() else {
        return false;
    };
    matches!(
        sema.resolve_path(&path),
        Some(PathResolution::Def(ModuleDef::EnumVariant(variant)))
            if variant.name(sema.db).as_str() == "Some"
                && Adt::Enum(variant.parent_enum(sema.db)) == adt
    ) && definitely_mutable(sema, &payload, &mut 64)
}

/// Preserve the known active variant when a direct enum constructor supplies the value.
fn mutable_variant(sema: &Sema<'_>, item: Const, ty: &Type<'_>) -> bool {
    let Some(Adt::Enum(_)) = ty.as_adt() else {
        return false;
    };
    let Some(source) = sema.source(item) else {
        return false;
    };
    let Some(ast::Expr::CallExpr(call)) = source.value.body() else {
        return false;
    };
    let Some(ast::Expr::PathExpr(callee)) = call.expr() else {
        return false;
    };
    let Some(path) = callee.path() else {
        return false;
    };
    matches!(
        sema.resolve_path(&path),
        Some(PathResolution::Def(ModuleDef::EnumVariant(_)))
    ) && call.arg_list().is_some_and(|args| {
        args.args().any(|argument| {
            sema.type_of_expr(&argument)
                .is_some_and(|ty| definitely_mutable(sema, &ty.original, &mut 64))
        })
    })
}

fn span(range: TextRange) -> Span {
    Span {
        start: range.start().into(),
        end: range.end().into(),
    }
}

pub(crate) fn of(sema: &Sema<'_>, source: &SourceFile, asked: Span) -> Result<Answer, Reason> {
    let operation = node::<ast::Expr>(source, asked).ok_or(Reason::NoNode)?;
    let none = || Answer::Spans(Vec::new());
    if !reference_context(&operation) {
        return Ok(none());
    }
    #[expect(
        clippy::wildcard_enum_match_arm,
        reason = "Only recognized operations borrow the constant"
    )]
    let (place, range) = match operation {
        ast::Expr::RefExpr(reference) if reference.raw_token().is_none() => {
            let operand = reference.expr().ok_or(Reason::NoNode)?;
            let range = if let ast::Expr::PrefixExpr(prefix) = &operand
                && prefix.op_kind() == Some(ast::UnaryOp::Deref)
                && sema.resolve_prefix_expr(prefix).is_some()
            {
                operand.syntax().text_range()
            } else {
                reference.syntax().text_range()
            };
            (operand, range)
        },
        ast::Expr::IndexExpr(index) => {
            let receiver = index.base().ok_or(Reason::NoNode)?;
            if ty(sema, &receiver)?.as_adt().is_none()
                || sema.resolve_index_expr(&index).is_none()
                || sema.expr_adjustments(&receiver).is_some_and(|adjustments| {
                    adjustments
                        .iter()
                        .any(|step| matches!(step.kind, Adjust::Deref(_)))
                })
            {
                return Ok(none());
            }
            (receiver, index.syntax().text_range())
        },
        ast::Expr::MethodCallExpr(call) => {
            let receiver = call.receiver().ok_or(Reason::NoNode)?;
            let Some(adjustments) = sema.expr_adjustments(&receiver) else {
                return Ok(none());
            };
            if !adjustments.iter().any(|step| {
                matches!(
                    step.kind,
                    Adjust::Borrow(AutoBorrow::Ref(_)) | Adjust::Deref(Some(_))
                )
            }) {
                return Ok(none());
            }
            let range = receiver.syntax().text_range();
            (receiver, range)
        },
        _ => return Ok(none()),
    };
    let Some(origin) = constant_place(sema, place.clone())? else {
        return Ok(none());
    };
    let borrowed = ty(sema, &place)?;
    let mutable = match origin {
        Place::TraitConstant(item) => mutable_optional_payload(sema, item, &borrowed),
        Place::Constant(item, projections) => {
            definitely_mutable(sema, &borrowed, &mut 64)
                || (projections.is_empty() && mutable_variant(sema, item, &borrowed))
                || product_value(sema, item, &projections)
        },
    };
    Ok(Answer::Spans(
        mutable.then(|| span(range)).into_iter().collect(),
    ))
}
