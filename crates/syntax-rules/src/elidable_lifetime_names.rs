use ra_ap_syntax::ast::HasGenericParams;
use ra_ap_syntax::{AstNode, SyntaxNode, ast::HasTypeBounds, ast};
use whippy_candidate::Candidate;
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::elidable_lifetime_names",
    groups: &["clippy::pedantic"],
    default: Level::Allow,
};

fn is_declaration(lifetime: &ast::Lifetime) -> bool {
    lifetime
        .syntax()
        .parent()
        .is_some_and(|parent| ast::LifetimeParam::can_cast(parent.kind()))
}

fn has_token_tree(node: &SyntaxNode) -> bool {
    node.descendants()
        .any(|descendant| descendant.kind() == ra_ap_syntax::SyntaxKind::TOKEN_TREE)
}

pub fn check(node: &SyntaxNode, candidates: &mut Vec<Candidate>) {
    let Some(implementation) = crate::syntax_cast::<ast::Impl>(node) else {
        return;
    };
    if has_token_tree(node) {
        return;
    }
    let Some(parameters) = implementation.generic_param_list() else {
        return;
    };
    let lifetime_parameters: Vec<_> = parameters
        .generic_params()
        .filter_map(|parameter| {
            if let ast::GenericParam::LifetimeParam(parameter) = parameter {
                Some(parameter)
            } else {
                None
            }
        })
        .collect();
    let [parameter] = lifetime_parameters.as_slice() else {
        return;
    };
    if parameter.type_bound_list().is_some() {
        return;
    }
    let Some(declaration) = parameter
        .lifetime()
        .and_then(|lifetime| lifetime.lifetime_ident_token())
    else {
        return;
    };
    let Some(self_type) = implementation.self_ty() else {
        return;
    };
    let name = declaration.text();
    let self_range = self_type.syntax().text_range();
    let mut used_in_self = false;
    for lifetime in node.descendants().filter_map(ast::Lifetime::cast) {
        if is_declaration(&lifetime)
            || lifetime
                .lifetime_ident_token()
                .is_none_or(|token| token.text() != name)
        {
            continue;
        }
        if used_in_self || !self_range.contains_range(lifetime.syntax().text_range()) {
            return;
        }
        used_in_self = true;
    }
    if used_in_self {
        candidates.push(Candidate {
            lint: &LINT,
            range: declaration.text_range(),
            message: "this lifetime name can be replaced with an anonymous lifetime",
        });
    }
}

#[cfg(test)]
#[path = "tests/elidable_lifetime_names.rs"]
mod tests;
