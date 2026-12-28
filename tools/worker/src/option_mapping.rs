//! Option-producing closures whose written exits only map or only filter.
use crate::{
    definition,
    iterator_maps::{
        Sema, argument, bare, canonical_type, local_of, one_parameter, ordinary_binding,
        resolved_type, written_path,
    },
};
use ra_ap_hir::{Local, ModuleDef, PathResolution};
use ra_ap_syntax::{AstNode, WalkEvent, ast, ast::HasArgList};
use whippy_evidence::Reason;

#[derive(Clone, Copy)]
enum Effect {
    Preserve,
    Map,
    Filter,
    Mixed,
}

impl Effect {
    fn combine(self, other: Self) -> Self {
        match (self, other) {
            (Self::Preserve, effect) | (effect, Self::Preserve) => effect,
            (Self::Map, Self::Map) => Self::Map,
            (Self::Filter, Self::Filter) => Self::Filter,
            _ => Self::Mixed,
        }
    }
}

fn variant(sema: &Sema<'_>, expr: &ast::Expr, name: &str) -> Result<bool, Reason> {
    let Some(path) = written_path(expr) else {
        return Ok(false);
    };
    let PathResolution::Def(ModuleDef::EnumVariant(variant)) =
        sema.resolve_path(&path).ok_or(Reason::Unresolved)?
    else {
        return Ok(false);
    };
    Ok(variant.name(sema.db).as_str() == name
        && definition::builtin_path(sema.db, ModuleDef::Adt(variant.parent_enum(sema.db).into()))
            .as_deref()
            == Some("option::Option"))
}

fn effect<'db>(
    sema: &Sema<'db>,
    input: Option<Local<'db>>,
    expr: ast::Expr,
) -> Result<Effect, Reason> {
    let expr = bare(expr)?;
    #[expect(
        clippy::wildcard_enum_match_arm,
        reason = "unrecognized expressions do not prove either transformation"
    )]
    match expr {
        ast::Expr::PathExpr(_) if variant(sema, &expr, "None")? => Ok(Effect::Filter),
        ast::Expr::CallExpr(call)
            if variant(sema, &bare(call.expr().ok_or(Reason::NoNode)?)?, "Some")? =>
        {
            let mut args = call.arg_list().ok_or(Reason::NoNode)?.args();
            let arg = bare(args.next().ok_or(Reason::NoNode)?)?;
            if args.next().is_some() {
                return Err(Reason::NoNode);
            }
            Ok(if input.is_some() && local_of(sema, &arg)? == input {
                Effect::Preserve
            } else {
                Effect::Map
            })
        },
        ast::Expr::MethodCallExpr(call)
            if call
                .name_ref()
                .is_some_and(|name| name.text() == "then_some") =>
        {
            let receiver = call.receiver().ok_or(Reason::NoNode)?;
            if input.is_some()
                && local_of(sema, &argument(&call)?)? == input
                && resolved_type(sema, &receiver)?.is_bool()
                && sema
                    .resolve_method_call(&call)
                    .ok_or(Reason::Unresolved)?
                    .module(sema.db)
                    .krate(sema.db)
                    .is_builtin(sema.db)
            {
                Ok(Effect::Filter)
            } else {
                Ok(Effect::Mixed)
            }
        },
        ast::Expr::BlockExpr(block) => {
            if let Some(tail) = block.tail_expr() {
                effect(sema, input, tail)
            } else {
                Ok(Effect::Preserve)
            }
        },
        ast::Expr::ReturnExpr(ret) => effect(sema, input, ret.expr().ok_or(Reason::NoNode)?),
        ast::Expr::IfExpr(branch) => {
            let yes = branch.then_branch().ok_or(Reason::NoNode)?;
            let no = match branch.else_branch().ok_or(Reason::NoNode)? {
                ast::ElseBranch::Block(it) => ast::Expr::BlockExpr(it),
                ast::ElseBranch::IfExpr(it) => ast::Expr::IfExpr(it),
            };
            Ok(effect(sema, input, ast::Expr::BlockExpr(yes))?.combine(effect(sema, input, no)?))
        },
        ast::Expr::MatchExpr(match_) => {
            let arms = match_.match_arm_list().ok_or(Reason::NoNode)?;
            arms.arms().try_fold(Effect::Preserve, |found, arm| {
                Ok(found.combine(effect(sema, input, arm.expr().ok_or(Reason::NoNode)?)?))
            })
        },
        _ => Ok(Effect::Mixed),
    }
}

pub fn of(sema: &Sema<'_>, callback: ast::Expr) -> Result<bool, Reason> {
    let ast::Expr::ClosureExpr(closure) = callback else {
        return Ok(false);
    };
    let parameter = one_parameter(&closure)?.pat().ok_or(Reason::NoNode)?;
    let binding = ordinary_binding(parameter.clone());
    let input = binding.as_ref().and_then(|pat| sema.to_def(pat));
    let body = closure.body().ok_or(Reason::NoNode)?;
    let mut found = effect(sema, input, body.clone())?;
    let mut visit = body.syntax().preorder();
    while let Some(event) = visit.next() {
        let WalkEvent::Enter(node) = event else {
            continue;
        };
        if ast::ClosureExpr::can_cast(node.kind()) || ast::Item::can_cast(node.kind()) {
            visit.skip_subtree();
        } else if ast::TryExpr::can_cast(node.kind()) || ast::MacroExpr::can_cast(node.kind()) {
            return Ok(false);
        } else if let Some(ret) = ast::ReturnExpr::cast(node) {
            found = found.combine(effect(sema, input, ret.expr().ok_or(Reason::NoNode)?)?);
        }
    }
    match found {
        Effect::Mixed => Ok(false),
        Effect::Preserve | Effect::Map => Ok(true),
        Effect::Filter => {
            if input.is_none() {
                return Ok(false);
            }
            let item = sema
                .type_of_pat(&parameter)
                .ok_or(Reason::UnknownType)?
                .original;
            let output = resolved_type(sema, &body)?;
            Ok(!item.contains_unknown()
                && item.is_copy(sema.db)
                && canonical_type(sema, &output, "option::Option")
                && output.type_arguments().next().as_ref() == Some(&item))
        },
    }
}
