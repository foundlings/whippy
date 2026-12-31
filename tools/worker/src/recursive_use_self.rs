//! Match a field type against its own ADT and identity arguments.
use ra_ap_hir::{Adt, ModuleDef, PathResolution};
use ra_ap_syntax::{
    AstNode, SourceFile, ast,
    ast::{HasGenericArgs, HasGenericParams, HasName},
};
use whippy_evidence::{Answer, Reason, Span};

use crate::{answer::node, extraction::Sema, iterator_argument::single_name};

pub(crate) fn of(sema: &Sema<'_>, source: &SourceFile, span: Span) -> Result<Answer, Reason> {
    let ty = node::<ast::PathType>(source, span).ok_or(Reason::NoNode)?;
    let path = ty.path().ok_or(Reason::NoNode)?;
    let owner = ty
        .syntax()
        .ancestors()
        .find_map(ast::Item::cast)
        .ok_or(Reason::NoNode)?;
    #[expect(
        clippy::wildcard_enum_match_arm,
        reason = "Other owners cannot establish recursive self parameters"
    )]
    let (adt, parameters) = match owner {
        ast::Item::Struct(owner) => (
            sema.to_def(&owner).map(Adt::Struct),
            owner.generic_param_list(),
        ),
        ast::Item::Enum(owner) => (
            sema.to_def(&owner).map(Adt::Enum),
            owner.generic_param_list(),
        ),
        _ => return Ok(Answer::Spans(Vec::new())),
    };
    let PathResolution::Def(ModuleDef::Adt(written)) =
        sema.resolve_path(&path).ok_or(Reason::Unresolved)?
    else {
        return Ok(Answer::Spans(Vec::new()));
    };
    let arguments = path
        .segment()
        .and_then(|segment| segment.generic_arg_list());
    let mut arguments = arguments.iter().flat_map(ast::GenericArgList::generic_args);
    let same = parameters
        .iter()
        .flat_map(ast::GenericParamList::generic_params)
        .all(|parameter| {
            arguments
                .next()
                .is_some_and(|argument| identity(parameter, argument))
        });
    Ok(Answer::Spans(
        (adt == Some(written) && same && arguments.next().is_none())
            .then_some(span)
            .into_iter()
            .collect(),
    ))
}

fn identity(parameter: ast::GenericParam, argument: ast::GenericArg) -> bool {
    match (parameter, argument) {
        (ast::GenericParam::LifetimeParam(parameter), ast::GenericArg::LifetimeArg(argument)) => {
            parameter
                .lifetime()
                .zip(argument.lifetime())
                .is_some_and(|(a, b)| a.text() == b.text())
        },
        (ast::GenericParam::TypeParam(parameter), ast::GenericArg::TypeArg(argument)) => argument
            .ty()
            .and_then(|ty| single_name(&ty))
            .zip(parameter.name())
            .is_some_and(|(a, b)| a.text() == b.text()),
        (ast::GenericParam::ConstParam(parameter), argument) => {
            let name = match argument {
                ast::GenericArg::TypeArg(argument) => argument.ty().and_then(|ty| single_name(&ty)),
                ast::GenericArg::ConstArg(argument) => argument.expr().and_then(|expr| {
                    let ast::Expr::PathExpr(expr) = expr else {
                        return None;
                    };
                    expr.path()?.as_single_name_ref()
                }),
                ast::GenericArg::AssocTypeArg(_) | ast::GenericArg::LifetimeArg(_) => None,
            };
            name.zip(parameter.name())
                .is_some_and(|(a, b)| a.text() == b.text())
        },
        _ => false,
    }
}
