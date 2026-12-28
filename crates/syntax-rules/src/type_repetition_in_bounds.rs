use std::collections::{BTreeMap, btree_map::Entry};

use crate::msrv::{self, Msrv};
use ra_ap_syntax::{
    AstNode, NodeOrToken, SyntaxKind, SyntaxNode,
    ast::{self, HasGenericParams, HasName, HasTypeBounds},
};
use whippy_candidate::Candidate;
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::type_repetition_in_bounds",
    groups: &["clippy::nursery"],
    default: Level::Allow,
};

const BOUND_THRESHOLD: usize = 4;

fn subject_key(ty: &ast::Type) -> Option<Vec<(SyntaxKind, String)>> {
    if ty.syntax().descendants().any(|child| {
        matches!(
            child.kind(),
            SyntaxKind::FOR_TYPE | SyntaxKind::MACRO_TYPE | SyntaxKind::INFER_TYPE
        )
    }) {
        return None;
    }
    Some(
        ty.syntax()
            .descendants_with_tokens()
            .filter_map(NodeOrToken::into_token)
            .filter(|token| !token.kind().is_trivia())
            .map(|token| {
                let kind = token.kind();
                let text = if matches!(kind, SyntaxKind::IDENT | SyntaxKind::LIFETIME_IDENT) {
                    crate::identifier(&token)
                } else {
                    token.text()
                };
                (kind, text.to_owned())
            })
            .collect(),
    )
}

pub fn check(node: &SyntaxNode, candidates: &mut Vec<Candidate>) {
    let Some(clause) = crate::syntax_cast::<ast::WhereClause>(node) else {
        return;
    };
    if !matches!(
        msrv::inherited(node),
        Some(Msrv::Unspecified | Msrv::Explicit(1, 15..) | Msrv::Explicit(2.., _))
    ) {
        return;
    }
    let mut counts = BTreeMap::new();
    if let Some(parameters) = node
        .parent()
        .and_then(ast::AnyHasGenericParams::cast)
        .and_then(|item| item.generic_param_list())
    {
        for parameter in parameters.generic_params() {
            if let ast::GenericParam::TypeParam(parameter) = parameter
                && let Some(name) = parameter.name().and_then(|name| name.ident_token())
                && let Some(bounds) = parameter.type_bound_list()
            {
                let count = bounds.bounds().count();
                if count > 0 {
                    counts.insert(
                        vec![(name.kind(), crate::identifier(&name).to_owned())],
                        count,
                    );
                }
            }
        }
    }

    for predicate in clause
        .predicates()
        .filter(|predicate| predicate.for_binder().is_none())
    {
        let (Some(ty), Some(bounds)) = (predicate.ty(), predicate.type_bound_list()) else {
            continue;
        };
        let Some(key) = subject_key(&ty) else {
            continue;
        };
        let count = bounds.bounds().count();
        if count == 0 {
            continue;
        }
        match counts.entry(key) {
            Entry::Vacant(entry) => {
                entry.insert(count);
            },
            Entry::Occupied(entry) if *entry.get() < BOUND_THRESHOLD && count < BOUND_THRESHOLD => {
                candidates.push(Candidate {
                    lint: &LINT,
                    range: ty.syntax().text_range(),
                    message: "this type has already been used as a bound predicate",
                });
            },
            Entry::Occupied(_) => {},
        }
    }
}

#[cfg(test)]
#[path = "tests/type_repetition_in_bounds.rs"]
mod tests;
