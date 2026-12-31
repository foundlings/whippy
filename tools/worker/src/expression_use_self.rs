//! Resolve the type portion of a constructor or associated expression path.
use ra_ap_hir::{Adt, AsAssocItem, AssocItem, AssocItemContainer, ModuleDef, PathResolution, Type};
use ra_ap_syntax::{AstNode, SourceFile, ast, ast::HasGenericArgs};
use whippy_evidence::{Answer, Reason, Span};

use crate::{answer::node, extraction::Sema, use_self::impl_owner};

pub(crate) fn of(sema: &Sema<'_>, source: &SourceFile, span: Span) -> Result<Answer, Reason> {
    let expr = node::<ast::Expr>(source, span).ok_or(Reason::NoNode)?;
    let owner = impl_owner(expr.syntax()).ok_or(Reason::NoNode)?;
    let receiver = sema
        .resolve_type(&owner.self_ty().ok_or(Reason::NoNode)?)
        .ok_or(Reason::UnknownType)?;
    let matched = replaceable_path(sema, &expr, &receiver);
    Ok(Answer::Spans(
        matched
            .into_iter()
            .map(|path| {
                let range = path.syntax().text_range();
                Span {
                    start: range.start().into(),
                    end: range.end().into(),
                }
            })
            .collect(),
    ))
}

fn replaceable_path(
    sema: &Sema<'_>,
    expression: &ast::Expr,
    receiver: &Type<'_>,
) -> Option<ast::Path> {
    #[expect(
        clippy::wildcard_enum_match_arm,
        reason = "Only expressions with a path name a self type"
    )]
    let path = match expression {
        ast::Expr::RecordExpr(record) => record.path()?,
        ast::Expr::PathExpr(path) => path.path()?,
        _ => return None,
    };
    let (resolution, substitution) = sema.resolve_path_with_subst(&path)?;
    let PathResolution::Def(definition) = resolution else {
        return None;
    };
    let direct = match definition {
        ModuleDef::Adt(adt @ Adt::Struct(_)) if Some(adt) == receiver.as_adt() => {
            Some(path.clone())
        },
        ModuleDef::EnumVariant(variant)
            if Some(Adt::Enum(variant.parent_enum(sema.db))) == receiver.as_adt() =>
        {
            path.qualifier()
        },
        ModuleDef::Module(_)
        | ModuleDef::Function(_)
        | ModuleDef::Adt(_)
        | ModuleDef::EnumVariant(_)
        | ModuleDef::Const(_)
        | ModuleDef::Static(_)
        | ModuleDef::Trait(_)
        | ModuleDef::TypeAlias(_)
        | ModuleDef::BuiltinType(_)
        | ModuleDef::Macro(_) => None,
    };
    let result = || result_type(sema, expression);
    if let Some(direct) = direct {
        return (result()? == *receiver && !explicit_lifetime(&direct)).then_some(direct);
    }
    let qualifier = path.qualifier()?;
    let PathResolution::Def(ModuleDef::Adt(adt)) = sema.resolve_path(&qualifier)? else {
        return None;
    };
    if Some(adt) != receiver.as_adt() || explicit_lifetime(&qualifier) {
        return None;
    }
    let item = match definition {
        ModuleDef::Function(function) => function.as_assoc_item(sema.db)?,
        ModuleDef::Const(constant) => constant.as_assoc_item(sema.db)?,
        ModuleDef::Module(_)
        | ModuleDef::Adt(_)
        | ModuleDef::EnumVariant(_)
        | ModuleDef::Static(_)
        | ModuleDef::Trait(_)
        | ModuleDef::TypeAlias(_)
        | ModuleDef::BuiltinType(_)
        | ModuleDef::Macro(_) => return None,
    };
    let AssocItemContainer::Impl(owner) = item.container(sema.db) else {
        return None;
    };
    let selected = owner.self_ty(sema.db);
    if selected.as_adt() != Some(adt) {
        return None;
    }
    if selected == *receiver {
        return Some(qualifier);
    }
    let only_type_parameters = ra_ap_hir::GenericDef::Adt(adt)
        .params(sema.db)
        .into_iter()
        .all(|parameter| matches!(parameter, ra_ap_hir::GenericParam::TypeParam(_)));
    let unchanged = only_type_parameters
        && substitution.is_some_and(|substitution| {
            let args = substitution.types(sema.db);
            let mut selected = selected.type_arguments();
            let mut receiver = receiver.type_arguments();
            loop {
                match (selected.next(), receiver.next()) {
                    (None, None) => return true,
                    (Some(generic), Some(expected)) => {
                        if generic == expected {
                            continue;
                        }
                        let Some(parameter) = generic.as_type_param(sema.db) else {
                            return false;
                        };
                        if !args.iter().any(|(name, actual)| {
                            name.as_str() == parameter.name(sema.db).as_str() && *actual == expected
                        }) {
                            return false;
                        }
                    },
                    _ => return false,
                }
            }
        });
    if unchanged {
        return Some(qualifier);
    }
    let AssocItem::Function(function) = item else {
        return None;
    };
    (function.ret_type(sema.db) == selected && result()? == *receiver).then_some(qualifier)
}

fn result_type<'db>(sema: &Sema<'db>, expr: &ast::Expr) -> Option<Type<'db>> {
    let call = expr.syntax().parent().and_then(ast::CallExpr::cast);
    if let Some(call) = call.filter(|call| {
        call.expr()
            .is_some_and(|callee| callee.syntax() == expr.syntax())
    }) {
        return sema
            .type_of_expr(&ast::Expr::CallExpr(call))
            .map(|ty| ty.original);
    }
    sema.type_of_expr(expr).map(|ty| ty.original)
}

fn explicit_lifetime(path: &ast::Path) -> bool {
    path.segment()
        .and_then(|segment| segment.generic_arg_list())
        .is_some_and(|args| {
            args.generic_args()
                .any(|arg| matches!(arg, ast::GenericArg::LifetimeArg(_)))
        })
}
