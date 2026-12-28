use ra_ap_syntax::{
    AstNode, SyntaxKind, SyntaxNode, SyntaxToken,
    ast::{self, HasGenericParams, HasName, HasTypeBounds},
};
use whippy_candidate::Candidate;
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::multiple_bound_locations",
    groups: &["clippy::all", "clippy::default", "clippy::style"],
    default: Level::Warn,
};

fn bounded_parameter(parameter: ast::GenericParam) -> Option<SyntaxToken> {
    #[expect(
        clippy::wildcard_enum_match_arm,
        reason = "only bounded type and lifetime parameters qualify"
    )]
    match parameter {
        ast::GenericParam::TypeParam(parameter)
            if parameter.type_bound_list()?.bounds().next().is_some() =>
        {
            parameter.name()?.ident_token()
        },
        ast::GenericParam::LifetimeParam(parameter)
            if parameter.type_bound_list()?.bounds().next().is_some() =>
        {
            parameter.lifetime()?.lifetime_ident_token()
        },
        _ => None,
    }
}

fn predicate_name(predicate: &ast::WherePred) -> Option<SyntaxToken> {
    predicate.type_bound_list()?.bounds().next()?;
    if let Some(lifetime) = predicate.lifetime() {
        return lifetime.lifetime_ident_token();
    }
    crate::plain_type_name(&predicate.ty()?)
}

pub fn check(node: &SyntaxNode, candidates: &mut Vec<Candidate>) {
    let Some(clause) = crate::syntax_cast::<ast::WhereClause>(node) else {
        return;
    };
    let Some(function) = clause.syntax().parent().and_then(ast::Fn::cast) else {
        return;
    };
    let Some(parameters) = function.generic_param_list() else {
        return;
    };
    for name in parameters.generic_params().filter_map(bounded_parameter) {
        let name_text = crate::identifier(&name);
        let lifetime = name.kind() == SyntaxKind::LIFETIME_IDENT;
        for _ in clause
            .predicates()
            .filter_map(|predicate| predicate_name(&predicate))
            .filter(|subject| {
                let subject_lifetime = subject.kind() == SyntaxKind::LIFETIME_IDENT;
                lifetime == subject_lifetime && crate::identifier(subject) == name_text
            })
        {
            candidates.push(Candidate {
                lint: &LINT,
                range: name.text_range(),
                message: "bound is defined in more than one place",
            });
        }
    }
}

#[cfg(test)]
#[path = "tests/multiple_bound_locations.rs"]
mod tests;
