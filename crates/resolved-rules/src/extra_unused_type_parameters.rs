use ra_ap_syntax::{
    AstNode, TextRange, TextSize,
    ast::{self, HasGenericArgs, HasGenericParams, HasName, HasTypeBounds, HasVisibility},
};
use whippy_candidate::Candidate;

pub static LINT: whippy_levels::Lint<'static> = whippy_levels::Lint {
    name: "clippy::extra_unused_type_parameters",
    groups: &["clippy::complexity", "clippy::all", "clippy::default"],
    default: whippy_levels::Level::Warn,
};

fn bare_parameter(ty: &ast::Type, name: &str) -> bool {
    match ty {
        ast::Type::RefType(reference) => reference.ty().is_some_and(|ty| bare_parameter(&ty, name)),
        ast::Type::ParenType(parentheses) => {
            parentheses.ty().is_some_and(|ty| bare_parameter(&ty, name))
        },
        ast::Type::PathType(path) => path.path().is_some_and(|path| {
            path.qualifier().is_none()
                && path.segment().is_some_and(|segment| {
                    segment.generic_arg_list().is_none()
                        && segment
                            .name_ref()
                            .is_some_and(|reference| reference.text() == name)
                })
        }),
        _ => false,
    }
}

fn used_in_function(function: &ast::Fn, name: &str) -> bool {
    function
        .syntax()
        .descendants()
        .filter_map(ast::NameRef::cast)
        .filter(|reference| reference.text() == name)
        .any(|reference| {
            let nested_function = reference
                .syntax()
                .ancestors()
                .filter_map(ast::Fn::cast)
                .next()
                .is_some_and(|owner| owner.syntax().text_range() != function.syntax().text_range());
            if nested_function {
                return false;
            }
            let is_bare_where_subject = reference
                .syntax()
                .ancestors()
                .filter_map(ast::WherePred::cast)
                .next()
                .and_then(|predicate| predicate.ty())
                .is_some_and(|ty| {
                    ty.syntax()
                        .text_range()
                        .contains_range(reference.syntax().text_range())
                        && bare_parameter(&ty, name)
                });
            !is_bare_where_subject
        })
        || function
            .syntax()
            .descendants()
            .filter_map(ast::MacroCall::cast)
            .any(|call| {
                call.syntax()
                    .descendants_with_tokens()
                    .any(|element| element.as_token().is_some_and(|token| token.text() == name))
            })
}

fn has_qualified_trait_bound(parameter: &ast::TypeParam) -> bool {
    parameter
        .type_bound_list()
        .into_iter()
        .flat_map(|bounds| bounds.bounds())
        .filter_map(|bound| bound.ty())
        .filter_map(|ty| match ty {
            ast::Type::PathType(path) => path.path(),
            _ => None,
        })
        .any(|path| path.qualifier().is_some())
}

fn unused_parameters(
    function: &ast::Fn,
    parameters: &ast::GenericParamList,
) -> Vec<ast::TypeParam> {
    parameters
        .generic_params()
        .filter_map(|parameter| match parameter {
            ast::GenericParam::TypeParam(parameter) => Some(parameter),
            _ => None,
        })
        .filter(|parameter| {
            !has_qualified_trait_bound(parameter)
                && parameter
                    .name()
                    .is_some_and(|name| !used_in_function(function, name.text()))
        })
        .collect()
}

fn diagnostic_range(parameters: &ast::GenericParamList, unused: &[ast::TypeParam]) -> TextRange {
    let all_are_unused = parameters
        .generic_params()
        .all(|parameter| matches!(parameter, ast::GenericParam::TypeParam(_)))
        && parameters.generic_params().count() == unused.len();
    if all_are_unused {
        return parameters.syntax().text_range();
    }
    let Some(first) = unused.first() else {
        return parameters.syntax().text_range();
    };
    let params = parameters.generic_params().collect::<Vec<_>>();
    let Some(index) = params
        .iter()
        .position(|parameter| parameter.syntax().text_range() == first.syntax().text_range())
    else {
        return first.syntax().text_range();
    };
    let Some(previous) = index.checked_sub(1).and_then(|index| params.get(index)) else {
        let range = first.syntax().text_range();
        return if range.start() == parameters.syntax().text_range().start() + TextSize::new(1) {
            range
        } else {
            TextRange::new(range.start() + TextSize::new(1), range.end())
        };
    };
    TextRange::new(
        previous.syntax().text_range().end(),
        first.syntax().text_range().end(),
    )
}

#[must_use]
pub fn check(node: &ra_ap_syntax::SyntaxNode) -> Vec<Candidate> {
    let Some(function) = ast::Fn::cast(node.clone()) else {
        return Vec::new();
    };
    let Some(parameters) = function.generic_param_list() else {
        return Vec::new();
    };
    let Some(body) = function.body() else {
        return Vec::new();
    };
    if body.stmt_list().is_none_or(|statements| {
        statements.statements().next().is_none() && statements.tail_expr().is_none()
    }) {
        return Vec::new();
    }
    if function
        .visibility()
        .is_some_and(|visibility| visibility.syntax().text() == "pub")
    {
        return Vec::new();
    }
    if node
        .parent()
        .and_then(|list| list.parent())
        .is_some_and(|owner| {
            ast::Trait::can_cast(owner.kind())
                || ast::Impl::cast(owner).is_some_and(|item| item.trait_().is_some())
        })
    {
        return Vec::new();
    }
    let unused = unused_parameters(&function, &parameters);
    if unused.is_empty() {
        return Vec::new();
    }
    vec![Candidate {
        lint: &LINT,
        range: diagnostic_range(&parameters, &unused),
        message: "type parameter goes unused in this function definition",
    }]
}

#[cfg(test)]
#[path = "tests/extra_unused_type_parameters.rs"]
mod tests;
