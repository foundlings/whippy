//! Written async declarations in explicitly reachable public traits.
use ra_ap_syntax::{AstNode, SyntaxNode, ast, ast::HasVisibility};
use whippy_candidate::Candidate;
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "async_fn_in_trait",
    groups: &[],
    default: Level::Warn,
};

#[must_use]
pub fn collect(file: &SyntaxNode) -> Vec<Candidate> {
    let mut candidates = Vec::new();
    let mut scopes = vec![file.clone()];
    while let Some(scope) = scopes.pop() {
        for node in scope.children() {
            if let Some(module) = ast::Module::cast(node.clone()) {
                if explicitly_public(module.visibility())
                    && let Some(items) = module.item_list()
                {
                    scopes.push(items.syntax().clone());
                }
                continue;
            }
            let Some(trait_item) = ast::Trait::cast(node) else {
                continue;
            };
            if !explicitly_public(trait_item.visibility()) {
                continue;
            }
            let Some(items) = trait_item.assoc_item_list() else {
                continue;
            };
            for item in items.assoc_items() {
                let ast::AssocItem::Fn(method) = item else {
                    continue;
                };
                let Some(async_token) = method.async_token() else {
                    continue;
                };
                candidates.push(Candidate {
                    lint: &LINT,
                    range: async_token.text_range(),
                    message: "use of `async fn` in definition of a publicly-reachable trait",
                });
            }
        }
    }
    candidates
}

fn explicitly_public(visibility: Option<ast::Visibility>) -> bool {
    visibility.is_some_and(|visibility| matches!(visibility.kind(), ast::VisibilityKind::Pub))
}

#[cfg(test)]
#[path = "tests/async_fn_in_trait.rs"]
mod tests;
