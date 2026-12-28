use std::collections::BTreeSet;

use ra_ap_syntax::{
    AstNode, NodeOrToken, SyntaxKind, SyntaxNode, WalkEvent,
    ast::{self, HasGenericParams, HasTypeBounds},
};
use whippy_candidate::Candidate;
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::extra_unused_lifetimes",
    groups: &["clippy::all", "clippy::complexity", "clippy::default"],
    default: Level::Warn,
};

fn declare(
    parameters: &ast::GenericParamList,
    signature: impl IntoIterator<Item = SyntaxNode>,
    uses: LifetimeUses,
    candidates: &mut Vec<Candidate>,
) {
    let declarations: Vec<_> = parameters
        .generic_params()
        .filter_map(|parameter| {
            let ast::GenericParam::LifetimeParam(parameter) = parameter else {
                return None;
            };
            if !matches!(uses, LifetimeUses::Impl) && parameter.type_bound_list().is_some() {
                return None;
            }
            parameter.lifetime()?.lifetime_ident_token()
        })
        .collect();
    if declarations.is_empty() {
        return;
    }
    let mut used = BTreeSet::new();
    for part in signature {
        let mut walk = part.preorder();
        while let Some(event) = walk.next() {
            let WalkEvent::Enter(node) = event else {
                continue;
            };
            if ast::Item::can_cast(node.kind())
                && node
                    .parent()
                    .is_some_and(|parent| ast::StmtList::can_cast(parent.kind()))
            {
                // A separate nested item cannot capture the owning lifetime.
                walk.skip_subtree();
                continue;
            }
            if ast::MacroType::can_cast(node.kind()) {
                return;
            }
            if ast::TokenTree::can_cast(node.kind()) {
                used.extend(
                    node.descendants_with_tokens()
                        .filter_map(NodeOrToken::into_token)
                        .filter(|token| token.kind() == SyntaxKind::LIFETIME_IDENT)
                        .map(|token| crate::identifier(&token).to_owned()),
                );
                walk.skip_subtree();
                continue;
            }
            if let Some(lifetime) = ast::Lifetime::cast(node)
                && let Some(token) = lifetime.lifetime_ident_token()
                && !is_declaration(&lifetime)
                && !(matches!(uses, LifetimeUses::Impl) && is_impl_outlives(&lifetime))
            {
                used.insert(crate::identifier(&token).to_owned());
            }
        }
    }
    for lifetime in declarations {
        if !used.contains(crate::identifier(&lifetime)) {
            candidates.push(Candidate {
                lint: &LINT,
                range: lifetime.text_range(),
                message: uses.message(),
            });
        }
    }
}

#[derive(Clone, Copy)]
enum LifetimeUses {
    Function,
    Impl,
    Bound,
}

impl LifetimeUses {
    fn message(&self) -> &'static str {
        match self {
            Self::Function => "this lifetime isn't used in the function definition",
            Self::Impl => "this lifetime isn't used in the impl",
            Self::Bound => "this lifetime isn't used in the type",
        }
    }
}

fn is_declaration(lifetime: &ast::Lifetime) -> bool {
    lifetime
        .syntax()
        .parent()
        .is_some_and(|parent| ast::LifetimeParam::can_cast(parent.kind()))
}

fn is_impl_outlives(lifetime: &ast::Lifetime) -> bool {
    let Some(parent) = lifetime.syntax().parent() else {
        return false;
    };
    let owner = if ast::WherePred::can_cast(parent.kind()) {
        Some(parent)
    } else if ast::TypeBound::can_cast(parent.kind()) {
        parent
            .parent()
            .and_then(|bounds| bounds.parent())
            .filter(|owner| {
                ast::TypeParam::can_cast(owner.kind())
                    || ast::LifetimeParam::can_cast(owner.kind())
                    || ast::WherePred::can_cast(owner.kind())
            })
    } else {
        None
    };
    owner
        .and_then(|owner| owner.parent())
        .and_then(|clause| clause.parent())
        .is_some_and(|item| ast::Impl::can_cast(item.kind()))
}

fn trait_impl_method(function: &ast::Fn) -> bool {
    function
        .syntax()
        .parent()
        .filter(|parent| ast::AssocItemList::can_cast(parent.kind()))
        .and_then(|list| list.parent())
        .and_then(ast::Impl::cast)
        .is_some_and(|implementation| implementation.for_token().is_some())
}

fn header(node: &SyntaxNode) -> impl Iterator<Item = SyntaxNode> {
    node.children().filter(|child| {
        matches!(
            child.kind(),
            SyntaxKind::GENERIC_PARAM_LIST
                | SyntaxKind::PARAM_LIST
                | SyntaxKind::RET_TYPE
                | SyntaxKind::WHERE_CLAUSE
        ) || ast::Type::can_cast(child.kind())
    })
}

pub fn check(node: &SyntaxNode, candidates: &mut Vec<Candidate>) {
    if let Some(function) = crate::syntax_cast::<ast::Fn>(node) {
        if let Some(parameters) = function.generic_param_list()
            && !trait_impl_method(&function)
            && function.abi().is_none()
        {
            declare(
                &parameters,
                header(node),
                LifetimeUses::Function,
                candidates,
            );
        }
    } else if let Some(implementation) = crate::syntax_cast::<ast::Impl>(node) {
        if let Some(parameters) = implementation.generic_param_list() {
            let items = implementation
                .assoc_item_list()
                .map(|items| items.syntax().clone());
            declare(
                &parameters,
                header(node).chain(items),
                LifetimeUses::Impl,
                candidates,
            );
        }
    } else {
        let (binder, ty) = if let Some(bound) = crate::syntax_cast::<ast::TypeBound>(node) {
            (bound.for_binder(), bound.ty())
        } else if let Some(bound) = crate::syntax_cast::<ast::ForType>(node) {
            (bound.for_binder(), bound.ty())
        } else {
            return;
        };
        if let Some(parameters) = binder.and_then(|binder| binder.generic_param_list())
            && let Some(ty) = ty
        {
            declare(
                &parameters,
                [ty.syntax().clone()],
                LifetimeUses::Bound,
                candidates,
            );
        }
    }
}

#[cfg(test)]
#[path = "tests/extra_unused_lifetimes.rs"]
mod tests;
