use ra_ap_syntax::{
    AstNode,
    ast::{self, HasGenericParams, HasName, HasVisibility},
};
use whippy_candidate::Candidate;

pub static LINT: whippy_levels::Lint<'static> = whippy_levels::Lint {
    name: "clippy::extra_unused_type_parameters",
    groups: &["clippy::complexity", "clippy::all", "clippy::default"],
    default: whippy_levels::Level::Warn,
};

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
    let declared = parameters
        .generic_params()
        .filter_map(|param| {
            if let ast::GenericParam::TypeParam(parameter) = param {
                parameter.name()
            } else {
                None
            }
        })
        .collect::<Vec<_>>();
    declared
        .into_iter()
        .filter_map(|name| {
            let text = name.text().to_string();
            let used = function
                .syntax()
                .descendants()
                .filter_map(ast::NameRef::cast)
                .filter(|reference| {
                    !reference
                        .syntax()
                        .ancestors()
                        .any(|ancestor| ast::GenericParamList::can_cast(ancestor.kind()))
                })
                .any(|reference| reference.text() == text);
            (!used).then_some(Candidate {
                lint: &LINT,
                range: parameters.syntax().text_range(),
                message: "type parameter goes unused in this function definition",
            })
        })
        .collect()
}

#[cfg(test)]
#[path = "tests/extra_unused_type_parameters.rs"]
mod tests;
